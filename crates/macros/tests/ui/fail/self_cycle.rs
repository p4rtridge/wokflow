use wokflow::{module, workflow};

struct Loop(u32);

#[module]
fn self_loop(v: &Loop) -> Loop {
    Loop(v.0)
}

workflow! {
    SelfCycleWorkflow { self_loop }
}

fn main() {}
