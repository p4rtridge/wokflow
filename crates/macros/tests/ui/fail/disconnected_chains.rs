use wokflow::{module, workflow};

struct A(u32);
struct B(u32);
struct C(u32);
struct D(u32);

#[module]
fn make_a() -> A {
    A(1)
}

#[module]
fn make_b(a: &A) -> B {
    B(a.0 + 1)
}

#[module]
fn make_c() -> C {
    C(2)
}

#[module]
fn make_d(c: &C) -> D {
    D(c.0 + 1)
}

workflow! {
    DisconnectedChainsWorkflow { make_a, make_b, make_c, make_d }
}

fn main() {
    let _ = DisconnectedChainsWorkflow::run::<B>();
}
