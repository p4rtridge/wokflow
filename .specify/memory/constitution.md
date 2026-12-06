# Project constitution

Rules that apply to every work item. A plan that breaks one of these must say
so explicitly and get approval for the exception.

<!-- Replace each placeholder. Keep rules short and checkable. -->

## Stack
- Language and version: Rust ([fill in edition / MSRV for root workspace; `ver1/` used Rust edition 2024])
- Frameworks: [fill in]
- Package manager and build command: Cargo; `cargo build`

## Testing
- Test command: `cargo test` ([fill in if adopting `cargo nextest` or additional suites])
- Tests are written before the implementation they cover.
- [fill in required test levels, e.g., unit, integration, UI/compile-fail]

## Code conventions
- Formatter and linter commands: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
- [fill in naming, module layout, error-handling rules]

## Architecture boundaries
- [fill in: what may depend on what; what must never be imported where]

## Never without explicit approval
- Adding a dependency
- Changing a public API or a database schema
- [fill in project-specific items]

## Definition of done (all items)
- Tests, linter, and build pass.
- `verification.md` is fully checked with evidence.
- Docs touched by the change are updated.
