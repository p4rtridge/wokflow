#!/bin/sh
# Reject committed compiled binaries and archive artifacts.
# Uses pure POSIX sh (no bash >= 4.2 required).
#
# Usage:
#   scripts/check-binary-artifacts.sh [--check] [files...]
#
# Exit codes: 0 = clean, 1 = disallowed artifacts found, 2 = usage error.

set -eu

usage() {
    echo "Usage: $0 [--check] [files...]" >&2
    exit 2
}

while [ $# -gt 0 ]; do
    case "$1" in
        --check)
            shift
            ;;
        -h|--help)
            echo "Usage: $0 [--check] [files...]"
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

ISSUES=0

check_file() {
    f="$1"
    is_excluded "$f" && return 0
    lower="$(printf '%s' "$f" | tr '[:upper:]' '[:lower:]')"
    case "$lower" in
        *.exe|*.dll|*.so|*.dylib|*.a|*.o|*.obj|*.rlib|*.rmeta|*.wasm|*.bin|*.tar|*.gz|*.tgz|*.bz2|*.xz|*.zst|*.zip|*.7z|*.rar|*.jar|*.class|*.pyc)
            echo "FAIL: disallowed binary/archive artifact: $f" >&2
            ISSUES=$((ISSUES + 1))
            ;;
    esac
}

if [ $# -gt 0 ]; then
    for file in "$@"; do
        check_file "$file"
    done
else
    tracked="$(git ls-files 2>/dev/null || true)"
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
    echo "Binary artifact check failed with $ISSUES issue(s)." >&2
    exit 1
fi

echo "OK: no disallowed binary artifacts found."
