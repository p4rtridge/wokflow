# Project constitution

Rules that apply to every work item. A plan that breaks one of these must say
so explicitly and get approval for the exception.

## Stack

- Language and version: Rust edition 2024, pinned toolchain / MSRV `1.100.1` (`rust-toolchain.toml`).
- Runtime and macro stack: Rust standard library only at runtime (`crates/wokflow`); proc macros (`crates/macros`) using `proc-macro2`, `quote`, and `syn`; dependencies centralized in root `Cargo.toml` (`[workspace.dependencies]`).
- Package manager and runner: Cargo (resolver 3), `just` (`just verify`, `just verify-deps`), and `prek` git hooks.

## Testing

- Test commands: `cargo nextest run --workspace` and `cargo test --workspace --doc` (`just test`; `cargo-nextest` does not run doctests).
- Tests precede implementation: write failing tests before implementing behavior changes.
- Required test levels: unit tests (`crates/*/src/`), public-API integration tests (`crates/wokflow/tests/`), compile-pass/fail UI tests (`trybuild` in `crates/macros/tests/`), and compilable doctests (`README.md`).
- On-demand quality tools: `cargo mutants -p wokflow` (`.cargo/mutants.toml`), `cargo llvm-cov nextest --workspace`, and `cargo hack`.

## Code conventions

- Verification pipeline (`just verify`, run in order on every change):
  - `cargo fmt --all -- --check`
  - `./scripts/check-file-length.sh --check` (`<= 1500` code lines per `.rs` file)
  - `cargo clippy --all-features --all-targets -- -D warnings`
  - `cargo nextest run --workspace`
  - `cargo test --workspace --doc`
  - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features`
- Dependency and TOML checks (`just verify-deps`, whenever dependencies or TOML files change):
  - `cargo sort --check --no-format --workspace` (always pass `--no-format` to stay compatible with `taplo`)
  - `taplo fmt --check`
  - `cargo machete --with-metadata`
  - `cargo deny check` (`MIT` license policy plus explicitly approved exceptions in `deny.toml`)
- Idiomatic Rust: prefer `FromStr`, `Display`, `From`, and `TryFrom` over free `parse_*`/`to_*` helpers; use structured error enums (`Result<T, E>`), not bare `String` errors.
- Imports and layout: imports at the top of files grouped as `std`, external crates, then `crate::` (avoid inline `use`); top-to-bottom ordering with public constants, types, and functions first, private helpers below.
- Safety and prose: no `unwrap()`/`expect()` on external I/O outside tests; no `dbg!()` or `todo!()` in committed code; precise variable names; plain technical prose.
- Comments: Comments explain WHY, not WHAT. Default to no comment. Add one only when a hidden constraint or workaround would surprise a future reader. Never reference the current task / PR.

## Architecture boundaries

- `crates/wokflow` has zero external runtime dependencies (depends only on `wokflow-macros`).
- `crates/macros/src/lib.rs` exports only proc-macro entry points; macro expansion and helper logic live in dedicated modules.
- UI compile-pass/fail tests live in `crates/macros/tests/` so runtime mutation testing (`cargo mutants -p wokflow`) excludes slow UI compilation suites.
- Runnable examples live at workspace root `examples/` (declared via `[[example]]` in `crates/wokflow/Cargo.toml`).

## Never without explicit approval

- Adding or upgrading any Cargo dependency (or adding licenses/exceptions to `deny.toml`).
- Changing a public Rust API or breaking an approved spec.
- Force-pushing, amending shipped commits, or bypassing git hooks (`--no-verify`).
- Running `cargo install` or installing external binaries onto the host machine.

## Definition of done (all items)

- `just verify` passes (plus `just verify-deps` when dependencies or TOML files change) and `prek run` passes before committing; any missing local tool is reported rather than claimed as passed.
- `verification.md` is fully checked with concrete evidence.
- Docs touched by the change are updated and build cleanly with `RUSTDOCFLAGS="-D warnings"`.
