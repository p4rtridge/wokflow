# Plan: 001-feat-dag-workflow

- **Version:** 1.0
- **Based on spec version:** 1.0
- **Status:** approved on 2026-12-10

## Approach

Implement `wokflow` as a two-crate Rust workspace (`crates/wokflow` for the runtime library and `crates/macros` for procedural macros) that shifts all dependency inference, DAG validation, topological sorting, and target prerequisite pruning into Rust compilation:

1. **Module annotation (`#[module]`):** Validates the function signature at macro expansion (`FR-001`), preserves the original function for direct calls, forwards only `cfg` and nested `cfg_attr(..., cfg(...))` attributes (`FR-012`), and emits a hidden marker type implementing private metadata, dependency, and invocation traits (`FR-001`, `FR-004`).
2. **Static workflow declaration (`workflow!`):** Rejects empty declarations at macro expansion (`FR-003`, `FR-005`), then emits per-output `Producer<Output, Consumer>` trait implementations so `rustc` resolves dependencies by true Rust type identity (`FR-002`), rejects missing direct/transitive inputs and missing targets with `#[diagnostic::on_unimplemented]` messages (`FR-006`, `FR-009`), and rejects duplicate/repeated producers through trait coherence (`FR-007`).
3. **Compile-time `const` graph planner:** Evaluates an iterative 3-color DFS (`compile_order`) and union-by-rank undirected connectivity check (`is_connected`) in `const` context, forced eagerly by a `const _: ()` guard so even private/unexecuted invalid workflows fail compilation with cycle-participant or disconnected-workflow diagnostics (`FR-003`, `FR-005`, `FR-008`). For any requested output type `T`, a `TargetPlan<T>` impl precomputes the pruned transitive prerequisite order (`compile_target`) at compile time (`FR-009`).
4. **Direct synchronous execution & enriched errors:** Each generated workflow exposes `plan()`, `plan_for::<T>()`, and `run::<T>()` directly with no separate public `Executor` layer (`FR-009`, `FR-010`, `FR-011`). `run::<T>()` allocates a fresh per-run indexed `ValueStore` carrying workflow name and `&'static [ModuleInfo]`, walks the precomputed target indices sequentially once per module, lends `&T` without `Clone`/`Send`/`Sync` bounds, moves out the owned `T`, and reports any storage invariant violation via an enriched `ExecutionError` carrying workflow name, slot index, module name (or valid slot count), expected type, and declared slot output type (`FR-013`, `FR-014`).
5. **UI tests in the macro crate:** Place `trybuild` compile-pass/fail tests in `crates/macros/tests/` with `wokflow` as a dev-dependency of `wokflow-macros`. This keeps macro diagnostic snapshots alongside the macros and ensures `cargo mutants -p wokflow` runs strictly against `wokflow`'s unit tests and fast public-API integration tests (`NFR-002`).

## Why this approach

- **Rust trait resolution over textual macro matching:** Only `rustc` knows true Rust type identity across type aliases, qualified paths, and distinct newtype wrappers (`FR-002`, `AC-003`). Textual matching in a proc macro cannot resolve type aliases or module paths.
- **`const fn` planning over runtime planning:** Computing `compile_order`, `is_connected`, and `compile_target` in `const` items satisfies zero runtime graph work (`FR-009`, `FR-010`) and eager compile-time rejection of cycles and disconnected graphs even for unexecuted workflows (`FR-005`, `FR-008`).
- **Direct `Workflow::run::<T>()` over a separate public `Executor` type:** Matches user direction to avoid an extra execution abstraction layer while keeping `plan()` and `plan_for::<T>()` completely side-effect-free (`FR-010`, `FR-011`).
- **Indexed `Vec<Option<Box<dyn Any>>>` over `TypeId`-keyed `HashMap`:** Compile-time slot indices avoid runtime hashing, map 1:1 to `MODULES[slot]` metadata for enriched `ExecutionError` diagnostics (`FR-014`), and store each value once with zero `Clone`/`Send`/`Sync` bounds (`FR-013`).
- **UI tests in `crates/macros/tests/` over `crates/wokflow/tests/`:** Cargo supports workspace dev-dependency cycles (`wokflow` -> `wokflow-macros` in `[dependencies]`, `wokflow-macros` -> `wokflow` in `[dev-dependencies]`). Putting `trybuild` in `crates/macros` keeps fast runtime mutation testing (`cargo mutants -p wokflow`) clean and fast while keeping all compile-fail coverage in `cargo nextest run --workspace`.

## Changes by file

| Path | Change | Requirement IDs |
|---|---|---|
| `Cargo.toml` | modify | `NFR-001`, `NFR-002` — add `crates/wokflow` and `crates/macros` to `workspace.members` |
| `README.md` | create | `NFR-002` — crate documentation and compilable doctest example |
| `crates/wokflow/Cargo.toml` | create | `NFR-001` — runtime library manifest depending only on `wokflow-macros` |
| `crates/wokflow/src/lib.rs` | create | `FR-009`, `FR-010`, `FR-011`, `FR-014`, `NFR-002` — crate root, public exports, `#![doc = include_str!("../../README.md")]`, hidden `__private` module |
| `crates/wokflow/src/module.rs` | create | `FR-002`, `FR-006`, `FR-011` — `ModuleInfo` and hidden `ModuleMetadata`, `Producer`, `Dependencies`, `RequestedOutput` traits |
| `crates/wokflow/src/planner.rs` | create | `FR-003`, `FR-008`, `FR-009`, `FR-011`, `NFR-002` — `Plan<N>`, `CompileResult<N>`, `const fn compile_order`, `const fn is_connected`, `const fn compile_target`, `CompiledWorkflow`, `TargetPlan`, and planner unit tests |
| `crates/wokflow/src/error.rs` | create | `FR-014`, `AC-018`, `NFR-002` — enriched `ExecutionError`, `Display`/`Error` impls, and unit tests |
| `crates/wokflow/src/runtime.rs` | create | `FR-010`, `FR-013`, `FR-014`, `AC-016`, `AC-018`, `NFR-002` — `ValueStore`, `Invoke`, `Invoker`, `ExecutableWorkflow`, `run_workflow`, and storage/borrowing/error unit tests |
| `crates/wokflow/examples/prices.rs` | create | `AC-001`, `AC-015`, `NFR-002` — runnable behavioral example |
| `crates/wokflow/tests/planning.rs` | create | `AC-001`–`AC-003`, `AC-013`, `AC-014`, `NFR-002`, `NFR-003` — public-API planning and zero-invocation integration tests |
| `crates/wokflow/tests/execution.rs` | create | `AC-001`, `AC-002`, `AC-015`–`AC-017`, `NFR-002`, `NFR-003` — public-API execution, once-per-run, branching, non-`Clone`/`!Send`/`!Sync`, many-inputs, tuple/unit, and permutation integration tests |
| `crates/macros/Cargo.toml` | create | `FR-001`, `FR-003`, `NFR-002` — proc-macro crate manifest (`proc-macro2`, `quote`, `syn`; dev-deps `wokflow`, `trybuild`) |
| `crates/macros/src/lib.rs` | create | `FR-001`, `FR-003`, `FR-012` — `#[module]` and `workflow!` entry points and `cfg`/`cfg_attr` filter helper |
| `crates/macros/src/module.rs` | create | `FR-001`, `FR-004`, `FR-012`, `AC-011`, `NFR-002` — `#[module]` signature validation, marker/trait codegen, and macro unit tests |
| `crates/macros/src/workflow.rs` | create | `FR-002`–`FR-010`, `AC-005`–`AC-012`, `NFR-002` — `workflow!` parsing, empty-workflow rejection, producer/planner/target/`run` codegen, eager validation guard, and macro unit tests |
| `crates/macros/tests/ui.rs` | create | `NFR-002` — `trybuild` test runner for `tests/ui/pass/*.rs` and `tests/ui/fail/*.rs` |
| `crates/macros/tests/ui/pass/reuse_and_unused.rs` | create | `AC-002`, `AC-004`, `FR-004`, `NFR-002` — compile-pass test for module reuse across workflows and unused valid workflows |
| `crates/macros/tests/ui/pass/signatures.rs` | create | `AC-003`, `AC-004`, `AC-017`, `FR-001`, `FR-012`, `NFR-002` — compile-pass test for 0..17 inputs, visibility, qualified paths, aliased imports, `cfg`/`cfg_attr`, direct calls, unit output |
| `crates/macros/tests/ui/fail/*.rs` and `*.stderr` | create | `AC-005`–`AC-012`, `FR-001`, `FR-003`, `FR-005`–`FR-010`, `NFR-002` — compile-fail fixtures covering: `empty_workflow`, `disconnected_isolate`, `disconnected_chains`, `missing_input`, `missing_transitive`, `duplicate_output`, `repeated_module`, `self_cycle`, `multi_cycle`, `unrelated_invalid`, `invalid_module`, `unsupported_functions`, `unsupported_inputs`, `static_input`, `missing_plan_target`, `missing_target` |
| `deny.toml` | modify (if needed, after approval) | `NFR-002` — only if `cargo deny check` reports non-MIT transitive dev-dependencies from `trybuild` |

## Data and interfaces

### Public Rust API (`wokflow`)

- **Macros:**
  - `#[wokflow::module]` — annotates a safe, synchronous, non-generic free function taking `&T` (non-`'static`) inputs and returning an owned `'static` output (default `()`). Preserves the function verbatim for direct calls.
  - `wokflow::workflow! { [vis] Name { mod_a, mod_b, ... } }` — declares a validated compile-time DAG workflow unit struct `Name`.
- **Inspectable types:**
  - `ModuleInfo`:
    - `pub fn name(&self) -> &'static str`
    - `pub fn inputs(&self) -> &'static [&'static str]`
    - `pub fn output(&self) -> &'static str`
  - `Plan<const N: usize>`:
    - `pub fn indices(&self) -> &[usize]`
    - `pub fn modules(&self) -> impl ExactSizeIterator<Item = &ModuleInfo>`
- **Generated inherent methods on each declared `Workflow`:**
  - `pub fn plan() -> &'static Plan<N>`
  - `pub fn plan_for<Output: 'static>() -> &'static Plan<N>` (bound: `Self: Producer<Output>`)
  - `pub fn run<Output: 'static>() -> Result<Output, ExecutionError>` (bound: `Self: Producer<Output>`)
- **Enriched error type (`FR-014`, `AC-018`):**

  ```rust
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub enum ExecutionError {
      InvalidSlot {
          workflow: Option<&'static str>,
          slot: usize,
          slot_count: usize,
      },
      MissingValue {
          workflow: Option<&'static str>,
          slot: usize,
          module: Option<&'static str>,
      },
      OccupiedSlot {
          workflow: Option<&'static str>,
          slot: usize,
          module: Option<&'static str>,
      },
      TypeMismatch {
          workflow: Option<&'static str>,
          slot: usize,
          module: Option<&'static str>,
          expected: &'static str,
          declared_output: Option<&'static str>,
      },
  }
  ```

  Implements `std::fmt::Display` and `std::error::Error`. When constructed during workflow execution, `workflow`, `module`, `slot_count`, and `declared_output` are populated from the workflow's static metadata (`CompiledWorkflow::NAME` and `CompiledWorkflow::MODULES`).

### Hidden Macro Support (`wokflow::__private`)

- Traits: `ModuleMetadata`, `Producer<T, Consumer = RequestedOutput>`, `Dependencies<W>`, `Invoke<W>`, `CompiledWorkflow` (`const NAME: &'static str; const MODULES: &'static [ModuleInfo];`), `ExecutableWorkflow`, `TargetPlan<T>`, `OrderAccess`.
- Types & functions: `RequestedOutput`, `CompileResult<N>`, `ValueStore`, `Invoker`, `compile_order`, `is_connected`, `compile_target`, `run_workflow`.

## Test strategy

Every requirement maps to failing-first tests across all layers specified in `NFR-002` and `NFR-003`:

1. **Unit tests (`crates/wokflow/src/` & `crates/macros/src/`):**
   - `planner.rs`: whole-graph ordering with duplicate input edges, singleton/connected/disconnected/empty connectivity (`FR-003`), self-cycle and multi-module cycle excluding blocked downstream consumers (`FR-008`), target prerequisite pruning (`FR-009`).
   - `error.rs` & `runtime.rs`: shared borrowing and pointer identity for non-`Clone`/`!Send`/`!Sync` values (`FR-013`, `AC-016`), owned extraction, and every enriched `ExecutionError` variant (`InvalidSlot`, `MissingValue`, `OccupiedSlot`, `TypeMismatch`) with workflow/module/slot_count/type formatting (`FR-014`, `AC-018`).
   - `macros/src/module.rs` & `macros/src/workflow.rs`: signature rejections (including `&'static T`, receiver, `where` clause, variadic, async, unsafe, extern, generic, owned/mutable input, borrowed output) and empty workflow rejection (`FR-001`, `FR-003`).
2. **Public-API integration tests (`crates/wokflow/tests/`):**
   - `planning.rs`: whole-workflow order, type alias matching (`AC-003`), target pruning excluding unrelated shared-source branch (`AC-014`), reordered declarations, `ModuleInfo` inspection (`AC-013`), and atomic call counters proving zero invocations (`NFR-003`).
   - `execution.rs`: end-to-end `PriceWorkflow` (`Receipt` = 6000 cents, `AC-015`), once-per-run counters and unrelated branch count = 0 (`NFR-003`), repeated runs executing afresh, non-`Clone`/`!Send`/`!Sync` branching and repeated same-type `&T` pointer equality (`AC-016`), 3 and 8 distinct inputs, tuple destructuring, omitted `()` output, `Result<T, E>` as ordinary data, and declaration-order permutation invariance (`AC-002`, `AC-017`, `NFR-003`).
3. **Compile-pass & compile-fail UI tests (`crates/macros/tests/`):**
   - `pass/reuse_and_unused.rs` and `pass/signatures.rs`: module reuse, unused valid workflows, visibility, qualified paths, aliased imports, `cfg`/`cfg_attr`, 0..17 inputs, direct calls (`AC-003`, `AC-004`, `AC-017`).
   - `fail/*.rs` (16 fixtures with reviewed `.stderr` snapshots): all compile-time error paths (`AC-005`–`AC-012`), including unexecuted invalid workflows.
4. **Doctest & example:**
   - `README.md` doctest via `cargo test --workspace --doc` and `cargo run --example prices` (`NFR-002`).
5. **Mutation testing & quality gates (`NFR-002`):**
   - Run `just verify` (`cargo fmt`, file-length check, `cargo clippy --all-features --all-targets -- -D warnings`, `cargo nextest run --workspace`, `cargo test --workspace --doc`, `RUSTDOCFLAGS="-D warnings" cargo doc`).
   - Run `just verify-deps` (`cargo sort --check --no-format --workspace`, `taplo fmt --check`, `cargo machete --with-metadata`, `cargo deny check`).
   - Run `cargo mutants -p wokflow` (executes `crates/wokflow` unit tests + `planning` and `execution` integration tests against all runtime library code, excluding `crates/macros` UI tests) and confirm every viable mutant is killed or explicitly justified as equivalent.

## Risks and mitigations

| Risk | Likelihood | Mitigation |
|---|---|---|
| `trybuild` transitive dev-dependencies include non-MIT crates (e.g. `Apache-2.0`-only `dissimilar` or `BSL-1.0` `ryu`) failing strict `deny.toml` | High | Check `cargo deny check` immediately after adding dependencies; report exact transitive crates and licenses for explicit user approval before updating `deny.toml`. |
| `#[module]` hidden marker struct shares the function's identifier in Rust's type namespace | Low | Document in `README.md` that users should not declare a type with the exact same name as an annotated function in the same scope; keep marker `#[doc(hidden)]` with private field. |
| `const` graph evaluation hits compiler const-eval step limits on very large workflows | Low | Iterative DFS and union-by-rank union-find use O(V + E) work with no recursion; note compiler resource limits in docs. |
| Workspace dev-dependency cycle (`wokflow` <-> `wokflow-macros`) affects `cargo publish` later | Medium | Both crates are workspace-local for v1 (unpublished); if published later, UI tests can specify a version or live in a dedicated test crate. |

## Constitution check

- [x] Complies with every rule in `.specify/memory/constitution.md` (plan and items 1 and 3 approved on 2026-12-10; item 2 for `deny.toml` remains conditional on explicit user approval if `cargo deny check` reports non-MIT transitive dev-dependencies; note `.specify/memory/constitution.md` still has unfilled template placeholders).
- **Explicit approvals requested before implementation (per `constitution.md` & `AGENTS.md`):**
  1. **New Cargo dependencies:**
     - `crates/macros` `[dependencies]`: `proc-macro2`, `quote`, `syn` (`MIT OR Apache-2.0`).
     - `crates/macros` `[dev-dependencies]`: `trybuild` (`MIT OR Apache-2.0`, with transitive dev-only crates to be audited via `cargo deny check`).
  2. **Potential `deny.toml` license allowance (dev-only):** If `trybuild`'s transitive dependencies require allowing `Apache-2.0` (or other OSI licenses) in `deny.toml`, we will report the exact list from `cargo deny check` and get approval before editing `deny.toml`.
  3. **Initial public Rust API:** Creating the public `wokflow` crate exports (`#[module]`, `workflow!`, `ModuleInfo`, `Plan`, `ExecutionError`).

## Rollback

Because the root workspace currently has `members = []` and no production crates, rolling back is removing `crates/`, `README.md`, and reverting `Cargo.toml` (and `deny.toml` if modified) to `members = []`. No existing code or persisted data is affected.

## Change log

| Version | Date | Level | What changed and why | Affects | Approved on |
|---|---|---|---|---|---|
| 1.0 | 2026-12-08 | initial | First version based on approved spec 1.0 | All files | 2026-12-10 |
