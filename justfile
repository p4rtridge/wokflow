# Local developer and agent task runner for wokflow
# Usage: `just` or `just --list`
# Note: Cargo build/lint/test recipes require at least one workspace member in Cargo.toml.

alias f := fmt
alias l := lint
alias t := test
alias v := verify

# Show all available recipes
default:
    @just --list

# Format Rust code
fmt:
    cargo fmt --all

# Check Rust formatting without modifying files
fmt-check:
    cargo fmt --all -- --check

# Format TOML files
toml-fmt:
    taplo fmt

# Check TOML formatting
toml-check:
    taplo fmt --check

# Lint Markdown files
md-lint:
    markdownlint --config .markdownlint.yml --ignore-path .markdownlintignore '**/*.md'

# Check spelling across repository
typos:
    typos

# Auto-fix spelling typos
typos-fix:
    typos --write-changes

# Enforce <= 1500 code lines per Rust file and clean allowlist
file-length:
    ./scripts/check-file-length.sh --check

# Reject committed compiled binaries and archives
binary-artifacts:
    ./scripts/check-binary-artifacts.sh --check

# Detect unused Cargo dependencies
machete:
    cargo machete --with-metadata

# Check RustSec advisories, MIT licenses, bans, and sources
deny:
    cargo deny check

# Run Clippy with all features and targets, denying warnings
lint:
    cargo clippy --all-features --all-targets -- -D warnings

# Run tests with nextest plus doctests (nextest does not run doctests)
test:
    cargo nextest run --workspace
    cargo test --workspace --doc

# Run Rust doctests
doctest:
    cargo test --workspace --doc

# Build rustdoc and fail on warnings or broken intra-doc links
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features

# Run all pre-commit hooks across the repository
hooks:
    prek run --all-files

# Run the per-loop agent verification pipeline in canonical order
verify: fmt-check file-length lint test doc

# Run TOML and dependency checks (when adding or changing deps or TOML files)
verify-deps: toml-check machete deny
