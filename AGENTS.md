# wokflow Agent Guidelines

Client-agnostic operational handbook for humans and AI coding agents working in this Rust repository.

## Project rules

All project rules — stack, testing requirements, coding and writing conventions, architecture boundaries, actions requiring explicit user approval, and definition of done — are defined in [`.specify/memory/constitution.md`](.specify/memory/constitution.md). Read and follow it as the single source of truth before making changes.

## Quick reference

Run verification in this exact order on every change (or invoke `just verify`):

```sh
# Formatting and lint
cargo fmt --all -- --check
./scripts/check-file-length.sh --check
cargo clippy --all-features --all-targets -- -D warnings

# Tests and docs
cargo nextest run --workspace
cargo test --workspace --doc
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```

When adding or changing dependencies or TOML files, also run (or invoke `just verify-deps`):

```sh
# Dependencies and TOML
cargo sort --check --no-format --workspace
taplo fmt --check
cargo machete --with-metadata
cargo deny check
```

Run `prek run` before committing. `markdownlint`, `typos`, and `scripts/check-binary-artifacts.sh` are excluded from the agent loop (deferred to CI; individual `just` recipes and `prek` hooks remain available).

## Repository structure

```text
wokflow/
├── .specify/memory/constitution.md  Project constitution (rules source of truth)
├── crates/
│   ├── wokflow/                     Runtime library crate and integration tests
│   └── macros/                      Procedural macros (`#[module]`, `workflow!`) and UI tests
└── examples/                        Runnable workspace examples
```

## Tooling and local setup

| Tool | Purpose | Hook / Runner |
|---|---|---|
| `rustup` (`1.100.1`) | Pinned `rustc`, `cargo`, `rustfmt`, `clippy` | `rust-toolchain.toml` |
| `prek` | Fast Rust drop-in for `.pre-commit-config.yaml` | `prek install`, `just hooks` |
| `just` | Local command runner | `just --list`, `just verify` |
| `taplo` | TOML formatting | `pre-commit`, `just toml-check` |
| `markdownlint-cli` | Markdown linting | `pre-commit`, `just md-lint` |
| `typos-cli` | Source and docs spellcheck | `pre-commit`, `just typos` |
| `cargo-machete` | Unused dependency detection | `just machete` |
| `cargo-deny` | Advisories, `MIT` license policy, bans, sources | `just deny` |
| `cargo-nextest` | Process-isolated parallel test runner | `just test` |
| `cargo-sort` | `Cargo.toml` section sorting (`--no-format`) | `pre-commit`, `just verify-deps` |
| `cargo-mutants` | On-demand mutation testing (`.cargo/mutants.toml`) | `just mutants` |
| `cargo-llvm-cov` | On-demand LLVM coverage with `nextest` | `just cov`, `just cov-html` |
| `cargo-hack` | On-demand Cargo feature-powerset check | `just hack` |

One-time developer setup (run explicitly by the user, never silently by an agent):

```sh
cargo install prek just taplo-cli typos-cli cargo-sort cargo-machete cargo-deny cargo-nextest --locked
npm install -g markdownlint-cli
prek install
```

Optional Tier 2 quality tools (install on demand):

```sh
cargo install cargo-mutants cargo-llvm-cov cargo-hack --locked
rustup component add llvm-tools-preview
```

## Pitfalls

- **`cargo-nextest` does not run doctests:** Always run `cargo test --workspace --doc` alongside `cargo nextest run` (`just test` runs both).
- **Strict license policy in `deny.toml`:** `MIT` (and explicitly approved `Unicode-3.0`) pass automatically; `Apache-2.0`-only, `BSD`, or other transitive crates will fail `cargo deny check` until explicitly approved and added to `deny.toml`.
- **`cargo-sort` requires `--no-format`:** Always pass `--no-format` (`cargo sort --no-format --workspace`) so it does not flatten multi-line arrays and fight `taplo`.
