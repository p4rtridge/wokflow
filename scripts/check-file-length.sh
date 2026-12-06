#!/bin/sh
# Enforce a maximum code-line limit on Rust (.rs) source files.
# Counts non-blank lines whose trimmed text does not start with `//`.
# Uses pure POSIX sh + awk (no bash >= 4.2 required).
#
# Usage:
#   scripts/check-file-length.sh [--check] [--max-lines N] [--allowlist PATH] [files...]
#
# Exit codes: 0 = clean, 1 = violations or stale allowlist entries, 2 = usage error.

set -eu

MAX_LINES=1500
ALLOWLIST="scripts/file-length-allowlist.txt"

usage() {
    echo "Usage: $0 [--check] [--max-lines N] [--allowlist PATH] [files...]" >&2
    exit 2
}

while [ $# -gt 0 ]; do
    case "$1" in
        --check)
            shift
            ;;
        --max-lines)
            [ $# -ge 2 ] || usage
            MAX_LINES="$2"
            shift 2
            ;;
        --allowlist)
            [ $# -ge 2 ] || usage
            ALLOWLIST="$2"
            shift 2
            ;;
        -h|--help)
            echo "Usage: $0 [--check] [--max-lines N] [--allowlist PATH] [files...]"
            exit 0
            ;;
        --)
            shift
            break
            ;;
        -*)
            echo "Unknown option: $1" >&2
            usage
            ;;
        *)
            break
            ;;
    esac
done

case "$MAX_LINES" in
    ''|*[!0-9]*)
        echo "Error: --max-lines must be a positive integer (got '$MAX_LINES')" >&2
        exit 2
        ;;
esac

is_excluded() {
    case "$1" in
        ver1/*|./ver1/*|target/*|./target/*|.git/*|./.git/*|.codegraph/*|./.codegraph/*)
            return 0
            ;;
        *)
            return 1
            ;;
    esac
}

count_code_lines() {
    awk '!/^[[:space:]]*$/ && !/^[[:space:]]*\/\// { c++ } END { print c + 0 }' "$1"
}

is_allowlisted() {
    target="$1"
    [ -f "$ALLOWLIST" ] || return 1
    awk -v t="$target" '
        {
            sub(/#.*/, "")
            gsub(/^[[:space:]]+|[[:space:]]+$/, "")
            if ($0 == t) { found = 1; exit }
        }
        END { exit(found ? 0 : 1) }
    ' "$ALLOWLIST"
}

ISSUES=0

# 1. Validate allowlist entries (fail on missing files or files back within limit).
if [ -f "$ALLOWLIST" ]; then
    allow_entries="$(awk '
        {
            sub(/#.*/, "")
            gsub(/^[[:space:]]+|[[:space:]]+$/, "")
            if ($0 != "") print $0
        }
    ' "$ALLOWLIST")"

    if [ -n "$allow_entries" ]; then
        old_ifs="$IFS"
        IFS='
'
        for entry in $allow_entries; do
            IFS="$old_ifs"
            if [ ! -f "$entry" ]; then
                echo "FAIL: $ALLOWLIST lists '$entry', which does not exist. Remove the entry." >&2
                ISSUES=$((ISSUES + 1))
            else
                lines="$(count_code_lines "$entry")"
                if [ "$lines" -le "$MAX_LINES" ]; then
                    echo "FAIL: $ALLOWLIST lists '$entry' ($lines code lines <= $MAX_LINES). Remove the stale entry." >&2
                    ISSUES=$((ISSUES + 1))
                fi
            fi
        done
        IFS="$old_ifs"
    fi
fi

# 2. Check candidate Rust files.
check_file() {
    f="$1"
    is_excluded "$f" && return 0
    case "$f" in
        *.rs) ;;
        *) return 0 ;;
    esac
    [ -f "$f" ] || return 0
    if is_allowlisted "$f"; then
        return 0
    fi
    lines="$(count_code_lines "$f")"
    if [ "$lines" -gt "$MAX_LINES" ]; then
        echo "FAIL: $f has $lines code lines (limit: $MAX_LINES). Split it or add it to $ALLOWLIST." >&2
        ISSUES=$((ISSUES + 1))
    fi
}

if [ $# -gt 0 ]; then
    for file in "$@"; do
        check_file "$file"
    done
else
    tracked="$(git ls-files '*.rs' 2>/dev/null || true)"
    if [ -n "$tracked" ]; then
        old_ifs="$IFS"
        IFS='
'
        for file in $tracked; do
            IFS="$old_ifs"
            check_file "$file"
        done
        IFS="$old_ifs"
    fi
fi

if [ "$ISSUES" -gt 0 ]; then
    echo "File length check failed with $ISSUES issue(s)." >&2
    exit 1
fi

echo "OK: all checked Rust files are within $MAX_LINES code lines and allowlist is clean."
