use wokflow::{module, workflow};

struct ValidInput(u32);
struct ValidOutput(u32);
struct CycA(u32);
struct CycB(u32);

#[module]
fn valid_source() -> ValidInput {
    ValidInput(1)
}

#[module]
fn valid_target(input: &ValidInput) -> ValidOutput {
    ValidOutput(input.0 + 1)
}

#[module]
fn bad_cycle_a(b: &CycB) -> CycA {
    CycA(b.0)
}

#[module]
fn bad_cycle_b(a: &CycA) -> CycB {
    CycB(a.0)
}

workflow! {
    UnrelatedInvalidWorkflow { valid_source, valid_target, bad_cycle_a, bad_cycle_b }
}

fn main() {
    let _ = UnrelatedInvalidWorkflow::run::<ValidOutput>();
}
