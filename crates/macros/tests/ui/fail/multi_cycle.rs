use wokflow::{module, workflow};

struct A(u32);
struct B(u32);
struct Downstream(u32);

#[module]
fn downstream_consumer(a: &A) -> Downstream {
    Downstream(a.0)
}

#[module]
fn cycle_a(b: &B) -> A {
    A(b.0)
}

#[module]
fn cycle_b(a: &A) -> B {
    B(a.0)
}

workflow! {
    MultiCycleWorkflow { downstream_consumer, cycle_a, cycle_b }
}

fn main() {}
