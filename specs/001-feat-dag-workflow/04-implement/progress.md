# Progress: 001-feat-dag-workflow

## Log
| Date | Tasks completed | Notes |
|---|---|---|
| 2026-12-10 | T001, T003, T004, T005, T006, T007 | Created workspace crates with centralized `[workspace.dependencies]` in root `Cargo.toml`. Audited Linux dependency licenses via `cargo metadata --offline`: `unicode-ident 1.0.27` (via `proc-macro2`) requires `Unicode-3.0` in addition to `MIT OR Apache-2.0`. Local tools `taplo`, `cargo-sort`, `cargo-machete`, `cargo-deny`, `cargo-nextest`, and `cargo-mutants` are not installed on `PATH`, so `T002` remains unchecked until confirmed. Implemented `module.rs`, `planner.rs`, and `error.rs` with 11 passing unit tests. Paused for per-phase user approval before completing `T008`–`T009`. |
| 2026-12-10 | T002 | Added `version = "0.1.0"` on internal workspace path deps in `Cargo.toml` to satisfy `wildcards = "deny"`, and added approved `"Unicode-3.0"` to `deny.toml` for `unicode-ident v1.0.27`. Verified `taplo fmt --check`, `cargo sort --check --no-format --workspace`, and `just deny` (`advisories ok, bans ok, licenses ok, sources ok`). `cargo machete` unused warnings remain expected until Phases 2–3 wire crates. |
| 2026-12-10 | T008, T009 | Implemented `ValueStore`, `Invoke`, `Invoker`, `ExecutableWorkflow`, and `run_workflow` in `crates/wokflow/src/runtime.rs` and wired public/hidden exports in `crates/wokflow/src/lib.rs` (`module` and `workflow` macro re-exports will be added once defined in Phase 3). Verified `cargo fmt --check`, file-length check, `cargo clippy --workspace --all-features --all-targets -- -D warnings`, `cargo nextest run --workspace` (16/16 passing), doctests, and `cargo doc`. Paused for user approval before Phase 3. |

## Deviations from the plan
| Task | What changed | Why | Spec or plan updated? |
|---|---|---|---|
| T001 | Centralized crate dependencies in root `Cargo.toml` (`[workspace.dependencies]`) and inherited via `.workspace = true` in crate manifests. | Requested by user during implementation. | No (manifest layout detail, same dependencies) |

## Follow-ups found (out of scope)
- `rust-toolchain.toml` specifies `channel = "1.100.1"`, while the installed toolchain is named `stable-x86_64-unknown-linux-gnu` (`rustc 1.100.1`). Commands currently pass `RUSTUP_TOOLCHAIN=stable`.
- Local dev tools (`cargo-mutants`) are missing from `PATH`.
- Consider replacing `ValueStore`'s `Vec<Option<Box<dyn Any>>>` with a macro-generated typed per-workflow state struct to avoid heap boxing (deferred for later decision).
