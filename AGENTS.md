# wokflow Agent Guidelines

Client-agnostic engineering handbook for humans and AI coding agents working in this Rust repository.

## STOP and ask the user before

- Adding or upgrading any Cargo dependency.
- Changing a public Rust API or breaking an approved spec.
- Reading, searching, or editing anything inside `ver1/` (excluded archived v1 git worktree).
- Force-pushing, amending shipped commits, or bypassing git hooks (`--no-verify`).
- Running `cargo install` or installing external binaries onto the host machine.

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

Run `prek run` before committing. `markdownlint`, `typos`, and `scripts/check-binary-artifacts.sh` are excluded from the agent loop (deferred to CI; individual `just` recipes and `prek` hooks remain available). If a required local tool is missing, report which check could not run rather than claiming it passed.

## Repository structure

```text
wokflow/
├── .specify/memory/constitution.md  Project constitution
└── specs/                           Spec-Driven Development (SDD) work items
```

Exclude `ver1/` from agent context (do not read, search, or index it unless explicitly asked).

## Rust and writing principles

1. **Idiomatic Rust over ad-hoc helpers:** Prefer `FromStr`, `Display`, `From`, and `TryFrom` over free `parse_*`/`to_*` helpers. Use structured error enums (`Result<T, E>`), not bare `String` errors.
2. **Imports at the top:** Avoid inline `use` statements inside functions or blocks. Group imports: `std`, external crates, then `crate::`.
3. **Top-to-bottom file layout:** Public constants, types, and functions first; private helpers below them; deeper helpers below those.
4. **Keep files focused (`<= 1500` code lines):** Split large `.rs` modules instead of growing monolithic files. `scripts/check-file-length.sh` enforces this cap (blank lines and `//` comments excluded) with a self-pruning allowlist.
5. **No `unwrap()` or `expect()` on external I/O** outside tests. Avoid `dbg!()` and `todo!()` in committed code (warned in workspace lints, denied by Clippy).
6. **Comments explain WHY, not WHAT:** Default to no comment. Add one only to explain a non-obvious invariant, constraint, or workaround. Never reference temporary tasks or PR numbers in code comments.
7. **Precise names:** Avoid cryptic single-letter variable names outside trivial closures or loop indices.
8. **Plain technical prose:** Avoid filler, hedging, em-dash overuse, and inflated claims in docs, commits, and error messages. State facts directly.
9. **Tests precede implementation:** Write failing tests before implementing behavior changes, covering unit tests, integration tests, and compilable doctests.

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
| `bacon` | Optional personal terminal watch-mode runner (`bacon.toml`) | `bacon` |

One-time developer setup (run explicitly by the user, never silently by an agent):

```sh
cargo install prek just taplo-cli typos-cli cargo-sort cargo-machete cargo-deny cargo-nextest --locked
npm install -g markdownlint-cli
prek install
```

Optional Tier 2 quality and watch-mode tools (install on demand):

```sh
cargo install cargo-mutants cargo-llvm-cov cargo-hack bacon --locked
rustup component add llvm-tools-preview
```

## Pitfalls

- **`cargo-nextest` does not run doctests:** Always run `cargo test --workspace --doc` alongside `cargo nextest run` (`just test` runs both).
- **Strict `MIT`-only license policy in `deny.toml`:** Dual-licensed `MIT OR Apache-2.0` crates pass automatically, but `Apache-2.0`-only, `BSD`, or `Unicode-3.0` transitive crates will fail `cargo deny check` until explicitly approved and added to `deny.toml`.
- **Empty virtual workspace (`members = []`):** Until the first crate is added to `Cargo.toml`, Cargo build/lint/test commands have no targets. Rust `prek` hooks trigger only on `types: [rust]`, so non-Rust commits remain green.
- **Excluded `ver1/` worktree:** `ver1/` is an archived untracked git worktree excluded from agent context and all harness checks. Do not read, search, or modify `ver1/` unless explicitly asked, and keep `ver1/` exclusions intact.
- **`cargo-sort` requires `--no-format`:** Always pass `--no-format` (`cargo sort --no-format --workspace`) so it does not flatten multi-line arrays and fight `taplo`.
