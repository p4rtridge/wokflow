# Spec: 001-feat-dag-workflow (feature)

- **Version:** 1.0
- **Status:** approved on 2026-12-08

## Summary

Users annotate ordinary synchronous Rust free functions as workflow modules and statically declare a named workflow listing those modules in any order. During compilation, the library infers dependencies from input and output types, validates the workflow DAG, and computes topological execution plans. Invalid module signatures and invalid workflow graphs fail to compile before any binary can run.

Users can inspect the precomputed whole-workflow order or a target-specific prerequisite order without invoking any module body, and execute a compiled workflow synchronously for a requested output type so only the required modules run once and return the output with its concrete Rust type preserved.

## User stories

### US-001: Declare and compile a workflow from annotated functions (P1)

As a library user, I want to annotate Rust functions and list them in a workflow declaration in any order without wiring dependency edges, so compilation infers the DAG and produces a validated topological plan.

- **AC-001** (FR-001, FR-002, FR-003, FR-009): Given `load_prices -> Prices`, `subtotal(&Prices) -> Subtotal`, `shipping(&Prices) -> Shipping`, and `receipt(&Subtotal, &Shipping) -> Receipt` listed in any order (for example `receipt`, `shipping`, `load_prices`, `subtotal`), when compiled, then compilation succeeds and the whole-workflow plan places `load_prices` before `subtotal` and `shipping`, and both before `receipt`, with every declared module appearing once.
- **AC-002** (FR-001, FR-003): Given a single zero-input source module, multiple independent sources converging on a common consumer, or multiple branches sharing a producer, declared in any order, when compiled, then compilation succeeds and yields a valid producer-before-consumer order.
- **AC-003** (FR-002): Given a consumer accepting a type alias of a producer's output type, when compiled, then the dependency matches by Rust type identity. Given two distinct wrapper types with identical inner fields, when compiled, then they remain distinct with no false edge or conflict.
- **AC-004** (FR-001, FR-004, FR-012): Given annotated functions with visibility modifiers, qualified type paths, aliased imports, conditional compilation attributes (`cfg` / `cfg_attr`), or reuse across multiple workflow declarations, when compiled, then each function remains directly callable and each workflow compiles and validates independently.

### US-002: Reject invalid modules and workflow graphs at compile time (P1)

As a library user, I want invalid module signatures and invalid workflow declarations to fail compilation with clear diagnostics, so configuration errors are caught before execution.

- **AC-005** (FR-003, FR-005): Given an empty workflow declaration containing zero modules, even if unused, when compiled, then compilation fails with a diagnostic naming the workflow and stating that it is empty.
- **AC-006** (FR-003, FR-005): Given a nonempty workflow whose inferred dependency graph has two or more weakly connected components (such as an isolated module beside another module or chain, or two disjoint chains), even if unused or requesting a target inside one component, when compiled, then compilation fails with a diagnostic naming the workflow and stating that it is disconnected.
- **AC-007** (FR-005, FR-006): Given a declared module whose direct or transitive input type has no producer in that workflow, even if never executed, when compiled, then compilation fails with a diagnostic identifying the workflow, the missing input type, and the consumer.
- **AC-008** (FR-005, FR-007): Given two declared modules producing the same output type (directly or via type alias), or the same module listed more than once in one workflow, when compiled, then compilation fails without silently choosing a producer.
- **AC-009** (FR-005, FR-008): Given a self-dependency or a multi-module dependency cycle, with or without downstream blocked modules, even if unused, when compiled, then compilation fails with a cycle-specific diagnostic naming the workflow and an actual module participating in the cycle rather than a downstream non-cycle module.
- **AC-010** (FR-005, FR-008): Given a workflow containing a valid target subgraph alongside an unrelated cycle or missing dependency, when compiled (even when only the valid target is requested), then compilation fails.
- **AC-011** (FR-001, FR-005): Given an unresolved module path, an unannotated function in a workflow declaration, or a module annotation applied to an `async`, `unsafe`, non-default-ABI, variadic, generic, receiver-bearing, owned-input, mutable-reference-input, `&'static`-input, or reference-returning function, when compiled, then compilation fails with a diagnostic stating the violation.
- **AC-012** (FR-009, FR-010): Given a valid workflow and a plan or execution request for an output type with no producer in that workflow, when compiled, then compilation fails with a diagnostic identifying the missing producer.

### US-003: Inspect precomputed whole-workflow and target plans without execution (P1)

As a library user, I want to inspect the precomputed whole-workflow plan and target-specific plan without executing module functions, so I can examine the resolved dependency order before running.

- **AC-013** (FR-009, FR-011): Given a valid compiled workflow, when inspecting its whole-workflow plan, then it exposes every declared module in producer-before-consumer order along with each module's qualified name, input type descriptions, output type description, and declaration-local slot index, without invoking any module body or performing runtime graph sorting.
- **AC-014** (FR-009, FR-011): Given a valid compiled workflow with a target and an unrelated valid branch sharing a prerequisite, when inspecting the target-specific plan for that target, then the plan contains only the target producer and its transitive prerequisites in dependency order, excludes the unrelated branch, and invokes no module body.

### US-004: Execute a compiled target plan synchronously (P2)

As a library user, I want to execute a compiled workflow directly for a requested output type, so selected modules run synchronously once in dependency order and return the typed value.

- **AC-015** (FR-010, FR-011, FR-013): Given the price workflow plus an unrelated valid branch sharing `Prices`, when executing for `Receipt`, then the returned `Receipt` reports a total of 6000 cents, each selected prerequisite and target runs exactly once, the unrelated branch does not run, and running twice invokes each selected module twice with fresh storage.
- **AC-016** (FR-010, FR-013): Given a producer returning a type that implements neither `Clone`, `Send`, nor `Sync`, consumed by multiple downstream modules including one taking repeated `&T` arguments of that type, when executed, then all consumers borrow the same produced instance by shared reference and the requested target value is moved to the caller.
- **AC-017** (FR-001, FR-010): Given modules with zero, one, two, three, eight, and seventeen shared-reference inputs, destructured tuple parameters, concrete generic or tuple outputs, and omitted return types (`()`), when compiled and executed, then all dependencies resolve and execution returns the expected typed outputs.
- **AC-018** (FR-014): Given an internal storage invariant failure (invalid slot, missing value, occupied slot, or type mismatch), when encountered during storage access or workflow execution, then it is returned as a structured error implementing `Display` and `std::error::Error` that includes the slot index together with actionable context: workflow name (when known), module name for in-bounds slots (or valid slot count for out-of-bounds slots), and expected type (plus declared slot output type when known) on type mismatch.

## Functional requirements

- **FR-001 (Supported module functions):** Support annotating safe, synchronous, non-generic Rust free functions (default ABI, non-variadic, no receiver, no generic parameters or `where` clause) as workflow modules. Annotated functions accept zero or any number of shared-reference inputs (`&T`, excluding `&'static T`) with no fixed library-imposed input count limit, allow repeated inputs of the same type and standard parameter destructuring patterns, and return one owned concrete `'static` output (omitting the return type produces `()`). Reject unsupported function forms, non-shared-reference inputs, `&'static` inputs, and borrowed return types at compile time. Annotated functions remain directly callable as normal Rust functions.
- **FR-002 (Type-based dependency inference):** Infer dependencies during compilation by matching each input's referent type to a declared module's output type in the same workflow using Rust type identity rather than textual spelling, function names, or declaration order. Type aliases match their underlying types; distinct wrapper types remain distinct even when wrapping identical fields. Users do not declare dependency edges or pass producer handles.
- **FR-003 (Static workflow membership and connectivity):** Workflows are declared statically as a named list of annotated module paths (with optional visibility) in any order; list order establishes membership only. Every workflow must contain at least one module and must be weakly connected (every pair of modules joined by a path of inferred dependency edges when direction is ignored). Single-module workflows, multiple sources converging on a common consumer, and multiple branches sharing a producer are valid.
- **FR-004 (Module reuse and scoping):** The same annotated module functions may belong to multiple separate workflow declarations. Producer uniqueness and dependency resolution are scoped per workflow. Visibility modifiers, qualified type paths, and aliased module imports are preserved.
- **FR-005 (Eager whole-workflow compile-time validation):** Validate every declared workflow eagerly at compile time, including private and unexecuted workflows. Reject empty workflows, disconnected workflows, unresolved module paths, and unannotated functions with compile-time diagnostics. If any part of a declared workflow is invalid, fail compilation even when callers request only a valid target subset.
- **FR-006 (Missing producer validation):** Fail compilation whenever any declared module requires a direct or transitive input type with no producer in the workflow. Diagnostics must identify the workflow, the missing input type, and the consumer. Zero-input source modules provide initial values.
- **FR-007 (Ambiguous and repeated producer validation):** Fail compilation whenever multiple declared modules in the same workflow produce the same output type (including via type aliases) or when the same module is listed more than once in a workflow. Never silently select among duplicate producers.
- **FR-008 (Cycle detection):** Fail compilation for any dependency cycle, including self-dependencies and multi-module cycles. Emit a cycle-specific diagnostic naming the workflow and an actual cycle participant, without labeling downstream non-cycle modules as cycle participants.
- **FR-009 (Compile-time whole-workflow and target planning):** Precompute at compile time:
  - A whole-workflow topological order placing every declared module once, with producers before consumers (independent branches may appear in any valid order).
  - For any statically requested output type produced by the workflow, a target-specific topological order containing only that output's producer and its transitive prerequisites, excluding unrelated valid branches.
  Fail compilation if a requested target output type has no producer in the workflow. Do not defer graph inference, validation, or topological sorting to runtime or first use.
- **FR-010 (Synchronous sequential execution):** Execute a compiled workflow directly for a statically requested output type `T`. Execution walks the precomputed target plan sequentially, invokes each selected module once, skips unrelated valid modules, and returns `Result<T, E>` with the concrete output type preserved. Execution performs no runtime graph inference, validation, topological sorting, or prerequisite traversal.
- **FR-011 (Plan inspection):** Inspecting whole-workflow or target plans must invoke zero module bodies. Plans expose:
  - Declaration-local module slot indices in precomputed order (reordering the declaration list preserves inferred dependencies and computed results, while declaration-local indices may change).
  - An exact-size iterator of module metadata in precomputed order, exposing each module's qualified name, textual input type descriptions, and textual output type description. Textual descriptions are diagnostic metadata and never determine graph edges.
- **FR-012 (Conditional compilation attributes):** Forward only conditional compilation attributes (`cfg` and `cfg_attr` wrapping `cfg`) from annotated module functions to generated items so function-only attributes do not break generated code.
- **FR-013 (Per-run storage and borrowing semantics):** Allocate fresh value storage for every execution so separate runs compute fresh results with no cross-run caching. Store each produced value once and lend shared references (`&T`) to all downstream consumers, including repeated same-type arguments to one module. Do not require produced types to implement `Clone`, `Send`, or `Sync`. Move the requested target output to the caller and drop intermediate values when the run finishes.
- **FR-014 (Execution errors and panic propagation):** Represent unexpected internal storage or slot invariant mismatches (invalid slot, missing value, occupied slot, type mismatch) with a structured error type implementing `Display` and `std::error::Error`. Enrich each error beyond a bare slot index with actionable diagnostic context: workflow name (when executing a workflow), module name for in-bounds slots (or valid slot count for out-of-bounds slots), and expected type (plus declared slot output type when known) on type mismatch. Invalid workflow graphs remain compile-time errors rather than runtime validation errors. Treat `Result<T, E>` module outputs as ordinary data values, not fallible workflow steps. Allow user function panics during execution to propagate normally.

## Behavioral example

```rust
struct Prices(Vec<u64>);
struct Subtotal(u64);
struct Shipping(u64);
struct Receipt(String);

fn load_prices() -> Prices;                         // [1000, 2000, 3000] cents
fn subtotal(prices: &Prices) -> Subtotal;           // sum: 6000 cents
fn shipping(prices: &Prices) -> Shipping;           // 0 cents for 3+ items, else 500
fn receipt(total: &Subtotal, shipping: &Shipping) -> Receipt;
```

Annotate these four functions as modules and declare them in a workflow in any order without manual edges. Compilation infers:

```text
              ┌─→ subtotal ─┐
load_prices ──┤             ├─→ receipt
              └─→ shipping ─┘
```

Inspecting the compiled plan yields `load_prices` before `subtotal` and `shipping`, and both before `receipt`, without calling any function. Executing for `Receipt` runs each module once and returns `Receipt("Total: 6000 cents")`.

## Non-functional requirements and verification

- **NFR-001 (No external runtime dependencies):** Planning and execution require only the Rust standard library at runtime, with no external workflow service, persistence store, or async runtime.
- **NFR-002 (Verification suite):** Verify behavior with unit tests for planning and storage invariants, compile-pass and compile-fail consumer tests covering valid and invalid declarations/signatures (including unexecuted invalid workflows), public-API planning and execution integration tests, and compilable documentation examples. Verify test quality on runtime library code with mutation testing exercised against both unit tests and public-API integration tests (excluding slow compile-fail consumer suites from routine mutation runs), with all viable mutants killed or explicitly justified as equivalent.
- **NFR-003 (Behavioral proofs):** Tests must verify that:
  - Plan inspection invokes zero module functions.
  - Target execution invokes each selected module once per run and unrelated valid modules zero times.
  - Branching and repeated same-type arguments work for types implementing neither `Clone`, `Send`, nor `Sync`, passing identical shared references.
  - Repeated runs execute modules afresh.
  - Reordering a workflow's module list preserves inferred dependencies and execution results.

## Edge cases

- Single-module workflow (valid).
- Empty workflow (compile error).
- Disconnected workflows: isolated module beside another module or chain; two disjoint chains even when requesting a target inside one chain (compile error).
- Multiple independent sources converging on a common consumer; multiple branches sharing a producer (valid in any declaration order).
- Missing direct input, missing transitive input, missing requested target for plan inspection or execution (compile error).
- Duplicate output producers (direct or via type alias); repeated inclusion of the same module (compile error).
- Self-cycle; multi-module cycle with downstream blocked node; unrelated cycle in a workflow whose requested target is otherwise valid (compile error).
- Type aliases matching underlying types versus distinct wrapper types with identical inner fields.
- Repeated same-type arguments; zero inputs; many inputs (for example 3, 8, and 17); tuple destructuring parameters; omitted return type (`()`); concrete generic and tuple outputs; `Result<T, E>` outputs treated as ordinary data.
- Same annotated functions reused across separate workflows; private and never-executed workflows (valid and invalid).
- Visibility modifiers, qualified paths, aliased module imports, conditional compilation attributes, and direct calls to annotated functions.

## Out of scope

- Empty workflows and disconnected multi-component workflows (including multiple disconnected chains, deferred to a later spec).
- Partial or target-only graph validation that ignores invalid unrelated subgraphs (deferred for later consideration).
- Runtime module registration, dynamic workflow membership, graph mutation, or runtime graph inference, validation, or sorting.
- External runtime input injection (initial values come from zero-input source modules in v1; external input injection is deferred to a later spec).
- Asynchronous module functions (`async fn`) and asynchronous or parallel execution (deferred to a later spec).
- Scheduling, cancellation, retries, timeouts, and panic recovery.
- Special fallible-step handling for `Result`-returning module functions.
- Persistence, checkpointing, cross-run caching, and distributed workers.
- Multiple producers of the same output type (including collecting multiple same-type outputs into one consumer, deferred to a later spec), automatic producer selection, and manual dependency-edge configuration.
- Owned-value inputs (`T`), mutable-reference inputs (`&mut T`), `&'static T` inputs, borrowed return types (`&T`), generic module functions, methods with receivers, `unsafe`/`extern`/variadic module functions, and multiple separately injectable outputs from one module.
- Custom library crate path overrides for renamed or re-exported crate imports (deferred for later consideration).

## Open markers

None.

## Change log

| Version | Date | Level | What changed and why | Affects | Approved on |
|---|---|---|---|---|---|
| 1.0 | 2026-12-08 | initial | Initial specification based on `ver1` behavior, refined during review (direct workflow execution, deferred features noted, enriched execution error context) | All requirements | 2026-12-08 |
