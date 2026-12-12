# wokflow

Compile-time DAG workflow library for Rust.

Annotate synchronous free functions with `#[wokflow::module]` and list them in `wokflow::workflow!` in any order. During compilation, `rustc` infers dependencies from input and output types, validates the entire workflow graph, and precomputes topological plans for whole-workflow inspection and target-specific execution.

## Example

```rust
use wokflow::{module, workflow};

struct Prices(Vec<u64>);
struct Subtotal(u64);
struct Shipping(u64);
#[derive(Debug, PartialEq, Eq)]
struct Receipt(String);

#[module]
fn load_prices() -> Prices {
    Prices(vec![1000, 2000, 3000])
}

#[module]
fn subtotal(prices: &Prices) -> Subtotal {
    Subtotal(prices.0.iter().sum())
}

#[module]
fn shipping(prices: &Prices) -> Shipping {
    Shipping(if prices.0.len() >= 3 { 0 } else { 500 })
}

#[module]
fn receipt(total: &Subtotal, ship: &Shipping) -> Receipt {
    Receipt(format!("Total: {} cents", total.0 + ship.0))
}

workflow! {
    PriceWorkflow {
        receipt,
        shipping,
        load_prices,
        subtotal,
    }
}

// Inspect the precomputed plan without invoking any module body.
let names: Vec<&str> = PriceWorkflow::plan()
    .modules()
    .map(|info| info.name())
    .collect();
assert_eq!(names.len(), 4);

// Execute synchronously for a target output type.
let result = PriceWorkflow::run::<Receipt>().unwrap();
assert_eq!(result, Receipt("Total: 6000 cents".to_owned()));
```

## Capabilities

- **Type-inferred dependencies:** Matches `&T` inputs to module outputs by Rust type identity (type aliases match underlying types; distinct wrapper types stay separate).
- **Eager compile-time validation:** Empty workflows, disconnected graphs, missing producers, duplicate producers, cycles, and unsupported signatures fail at compile time even if never executed.
- **Zero-invocation plan inspection:** `Workflow::plan()` and `Workflow::plan_for::<T>()` expose precomputed slot indices and `ModuleInfo` metadata without running module bodies.
- **Direct synchronous execution:** `Workflow::run::<T>()` allocates fresh per-run storage, runs only required modules once, borrows `&T` without requiring `Clone`, `Send`, or `Sync`, and moves `T` to the caller.

## Notes

- `#[wokflow::module]` generates a hidden marker type sharing the function's identifier in Rust's type namespace. Avoid declaring a struct, enum, or type alias with the exact same name as an annotated function in the same scope.
- Graph validation and topological sorting run during `const` evaluation (`O(V + E)` iterative algorithms), subject to `rustc`'s const-evaluation resource limits on very large workflows.
