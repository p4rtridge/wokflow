use wokflow::{module, workflow};

struct SourceA(u32);
struct SourceB(u32);
struct Combined(u32);
struct BranchLeft(u32);
struct BranchRight(u32);
struct AltSourceA(u32);

#[module]
fn make_a() -> SourceA {
    SourceA(10)
}

#[module]
fn make_b() -> SourceB {
    SourceB(20)
}

#[module]
fn combine(a: &SourceA, b: &SourceB) -> Combined {
    Combined(a.0 + b.0)
}

#[module]
fn left(a: &SourceA) -> BranchLeft {
    BranchLeft(a.0 + 1)
}

#[module]
fn right(a: &SourceA) -> BranchRight {
    BranchRight(a.0 + 2)
}

#[module]
fn make_alt_a() -> AltSourceA {
    AltSourceA(99)
}

// Single-module workflow
workflow! {
    pub SingleWorkflow { make_a }
}

// Converging sources in reverse order; reuses make_a
workflow! {
    pub ConvergingWorkflow { combine, make_b, make_a }
}

// Branching workflow sharing make_a; reuses make_a
workflow! {
    pub BranchingWorkflow { right, left, make_a }
}

// Unused private valid workflow; independent scoping
workflow! {
    UnusedPrivateWorkflow { make_alt_a }
}

fn main() {
    assert_eq!(SingleWorkflow::plan().indices().len(), 1);
    assert_eq!(ConvergingWorkflow::run::<Combined>().unwrap().0, 30);
    assert_eq!(BranchingWorkflow::run::<BranchLeft>().unwrap().0, 11);
    assert_eq!(BranchingWorkflow::run::<BranchRight>().unwrap().0, 12);
}
