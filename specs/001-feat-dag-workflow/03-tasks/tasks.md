# Tasks: 001-feat-dag-workflow

- **Built from plan version:** 1.0

## Phase 1: Setup

- [x] T001 (NFR-001, NFR-002) Add `crates/wokflow` and `crates/macros` to `workspace.members` in `Cargo.toml`, create `crates/wokflow/Cargo.toml` (depending only on `wokflow-macros`) and `crates/macros/Cargo.toml` (`proc-macro2`, `quote`, `syn`; dev-dependencies `wokflow`, `trybuild`), and add minimal placeholder crate roots `crates/wokflow/src/lib.rs` and `crates/macros/src/lib.rs` so Cargo resolves the workspace.
- [x] T002 (NFR-002) Run `just verify-deps` (`cargo sort --check --no-format --workspace`, `taplo fmt --check`, `cargo machete --with-metadata`, `cargo deny check`) to audit manifests and transitive licenses; if `trybuild` introduces non-MIT dev-only crates, pause and get explicit user approval before updating `deny.toml`.

## Phase 2: Foundation (Runtime Metadata, Planner, Error, Storage)

- [x] T003 (FR-002, FR-006, FR-011, NFR-002) Create `crates/wokflow/src/module.rs` with `ModuleInfo` (`name`, `inputs`, `output`), unit tests for `ModuleInfo`, and hidden traits (`ModuleMetadata`, `Producer` with `#[diagnostic::on_unimplemented]`, `Dependencies`, `RequestedOutput`), plus empty module stubs (`crates/wokflow/src/planner.rs`, `crates/wokflow/src/error.rs`, `crates/wokflow/src/runtime.rs`) wired into `crates/wokflow/src/lib.rs`.
- [x] T004 [P] (FR-003, FR-008, FR-009, FR-011, NFR-002) Write failing planner unit tests and stub API (`Plan<N>`, `CompileResult<N>`, `compile_order`, `is_connected`, `compile_target`, `CompiledWorkflow`, `TargetPlan`, `OrderAccess`) in `crates/wokflow/src/planner.rs` covering topological ordering with duplicate edges, singleton/connected/disconnected/empty connectivity, self-cycle and multi-module cycle detection excluding downstream blocked nodes, and target prerequisite pruning.
- [x] T005 [P] (FR-014, AC-018, NFR-002) Write failing error unit tests and the enriched `ExecutionError` enum (`InvalidSlot`, `MissingValue`, `OccupiedSlot`, `TypeMismatch`) in `crates/wokflow/src/error.rs` verifying `Display` and `std::error::Error` formatting with workflow name, slot index, module name or valid slot count, expected type, and declared output type.
- [x] T006 (FR-003, FR-008, FR-009, FR-011) Implement `Plan<N>`, `const fn compile_order` (iterative 3-color DFS), `const fn is_connected` (union-by-rank), `const fn compile_target`, `CompiledWorkflow`, and `TargetPlan` in `crates/wokflow/src/planner.rs` until planner unit tests pass.
- [x] T007 (FR-014, AC-018) Implement `Display`, `std::error::Error`, and diagnostic helpers for `ExecutionError` in `crates/wokflow/src/error.rs` until error unit tests pass.
- [x] T008 (FR-010, FR-013, FR-014, AC-016, AC-018, NFR-002) Write failing runtime storage and invocation unit tests with stub types (`ValueStore`, `Invoke`, `Invoker`, `ExecutableWorkflow`, `run_workflow`) in `crates/wokflow/src/runtime.rs` covering shared borrowing and pointer identity for non-`Clone`/`!Send`/`!Sync` values, owned target extraction, fresh per-run storage, and all four enriched `ExecutionError` variants.
- [x] T009 (FR-010, FR-013, FR-014, AC-016, AC-018) Implement `ValueStore`, `Invoke`, `Invoker`, `ExecutableWorkflow`, and `run_workflow` in `crates/wokflow/src/runtime.rs`, and wire public exports (`ModuleInfo`, `Plan`, `ExecutionError`, `module`, `workflow`) and hidden `__private` re-exports in `crates/wokflow/src/lib.rs`, until runtime unit tests pass.

## Phase 3: US-001 — Module Annotation and Workflow Compilation

- [ ] T010 (FR-001, FR-004, FR-012, AC-011, NFR-002) Write failing macro unit tests in `crates/macros/src/module.rs` covering `#[module]` signature rejections (`async`, `unsafe`, non-default ABI, variadic, generics, `where` clause, receiver, owned input, `&mut` input, `&'static` input, borrowed return type) and `cfg`/`cfg_attr` forwarding, with macro module wiring in `crates/macros/src/lib.rs`.
- [ ] T011 (FR-001, FR-004, FR-012) Implement `#[module]` expansion and `cfg`/`cfg_attr` attribute filtering in `crates/macros/src/module.rs` and `crates/macros/src/lib.rs` (preserving the original function for direct calls and generating the hidden marker implementing `ModuleMetadata`, `Dependencies`, and `Invoke`) until `module` macro unit tests pass.
- [ ] T012 (FR-002, FR-003, FR-005, FR-006, FR-007, FR-008, FR-009, FR-010, AC-005, NFR-002) Write failing macro unit tests in `crates/macros/src/workflow.rs` covering `workflow!` syntax parsing (optional visibility, module path lists, trailing commas) and empty-workflow rejection, with `workflow!` entry-point wiring in `crates/macros/src/lib.rs`.
- [ ] T013 (FR-002, FR-003, FR-004, FR-005, FR-006, FR-007, FR-008, FR-009, FR-010) Implement `workflow!` expansion in `crates/macros/src/workflow.rs` and `crates/macros/src/lib.rs` (generating the workflow struct, per-output `Producer` impls, `CompiledWorkflow`, `ExecutableWorkflow`, eager `const _: ()` validation guard checking connectivity and cycles, `TargetPlan`, and inherent `plan()`, `plan_for::<T>()`, and `run::<T>()` methods) until `workflow` macro unit tests pass.
- [ ] T014 (FR-001, FR-002, FR-003, FR-004, FR-012, AC-002, AC-003, AC-004, AC-017, NFR-002) Create `crates/macros/tests/ui.rs` (`trybuild` runner) and compile-pass fixtures `crates/macros/tests/ui/pass/reuse_and_unused.rs` and `crates/macros/tests/ui/pass/signatures.rs` (0..17 inputs, visibility, qualified paths, aliased imports, type aliases vs distinct wrappers, `cfg`/`cfg_attr`, module reuse across workflows, unused valid workflows, direct calls, unit output) and verify they compile cleanly.

## Phase 4: US-002 — Compile-Time Rejection of Invalid Modules and Graphs

- [ ] T015 (FR-001, FR-003, FR-005, AC-005, AC-006, AC-011, NFR-002) Add compile-fail fixtures and reviewed `.stderr` snapshots in `crates/macros/tests/ui/fail/` for `empty_workflow`, `disconnected_isolate`, `disconnected_chains`, `invalid_module`, `unsupported_functions`, `unsupported_inputs`, and `static_input`, adjusting macro diagnostics if needed so every error matches `AC-005`, `AC-006`, and `AC-011`.
- [ ] T016 (FR-005, FR-006, FR-007, FR-008, FR-009, FR-010, AC-007, AC-008, AC-009, AC-010, AC-012, NFR-002) Add compile-fail fixtures and reviewed `.stderr` snapshots in `crates/macros/tests/ui/fail/` for `missing_input`, `missing_transitive`, `duplicate_output`, `repeated_module`, `self_cycle`, `multi_cycle`, `unrelated_invalid`, `missing_plan_target`, and `missing_target`, verifying diagnostics identify the workflow, missing input/consumer, cycle participants (excluding downstream blocked nodes), and missing targets.

## Phase 5: US-003 — Plan Inspection Without Execution

- [ ] T017 (FR-002, FR-003, FR-009, FR-011, AC-001, AC-002, AC-003, AC-013, AC-014, NFR-002, NFR-003) Add public-API planning integration tests in `crates/wokflow/tests/planning.rs` verifying whole-workflow topological order, target pruning excluding unrelated shared-source branches, type alias matching vs distinct wrappers, declaration-order permutations, `ModuleInfo` fields and exact-size iteration, and atomic call counters proving zero module invocations during `plan()` and `plan_for::<T>()`.

## Phase 6: US-004 — Synchronous Target Execution and Documentation

- [ ] T018 (FR-001, FR-010, FR-013, FR-014, AC-001, AC-002, AC-015, AC-016, AC-017, NFR-002, NFR-003) Add public-API execution integration tests in `crates/wokflow/tests/execution.rs` verifying `PriceWorkflow` (`Receipt` = 6000 cents), once-per-run counters with unrelated branch count = 0, fresh storage across repeated runs, non-`Clone`/`!Send`/`!Sync` branching and repeated `&T` pointer equality, 0/1/2/3/8/17 inputs, destructured tuple parameters, concrete generic/tuple/`()`/`Result<T, E>` outputs, declaration-order permutation invariance, and normal panic propagation.
- [ ] T019 [P] (AC-001, AC-015, NFR-002) Create runnable behavioral example in `crates/wokflow/examples/prices.rs` demonstrating plan inspection and synchronous execution for `Receipt` (`6000` cents) and verify `cargo run --example prices`.
- [ ] T020 [P] (NFR-002) Create `README.md` with crate overview, API usage, marker-name caveat, and compilable doctest example, and wire `#![doc = include_str!("../../README.md")]` in `crates/wokflow/src/lib.rs`.

## Final Phase: Verification

- [ ] T021 (NFR-001, NFR-002, NFR-003) Run `just verify` (`cargo fmt --all -- --check`, `./scripts/check-file-length.sh --check`, `cargo clippy --all-features --all-targets -- -D warnings`, `cargo nextest run --workspace`, `cargo test --workspace --doc`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features`) and `just verify-deps`, and confirm all checks pass.
- [ ] T022 (NFR-002) Run `cargo mutants -p wokflow` against `wokflow`'s unit tests and public-API integration tests; add targeted tests to kill every viable surviving mutant or explicitly justify equivalent mutants.
- [ ] T023 (—) Complete `specs/001-feat-dag-workflow/04-implement/verification.md` with command and test evidence for every requirement and acceptance criterion, log implementation notes in `specs/001-feat-dag-workflow/04-implement/progress.md`, and update item and registry statuses to `done`.

## Dependencies

- `T002` needs `T001`.
- `T003` needs `T002`.
- `T004` and `T005` need `T003` (can run in parallel).
- `T006` needs `T004`; `T007` needs `T005`.
- `T008` needs `T003`, `T006`, and `T007`; `T009` needs `T008`.
- `T010` needs `T009`; `T011` needs `T010`.
- `T012` needs `T011`; `T013` needs `T012`.
- `T014`, `T015`, `T016`, `T017`, and `T018` need `T013` (`T015` and `T016` also need `T014`'s `trybuild` runner).
- `T019` and `T020` need `T013` (can run in parallel).
- `T021` needs `T014`–`T020`.
- `T022` needs `T021`.
- `T023` needs `T022`.
