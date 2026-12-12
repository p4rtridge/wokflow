use wokflow::{module, workflow};

struct A(u32);
struct B(u32);
struct Isolated(u32);

#[module]
fn make_a() -> A {
    A(1)
}

#[module]
fn make_b(a: &A) -> B {
    B(a.0 + 1)
}

#[module]
fn orphan() -> Isolated {
    Isolated(99)
}

workflow! {
    DisconnectedIsolateWorkflow { make_a, make_b, orphan }
}

fn main() {}
