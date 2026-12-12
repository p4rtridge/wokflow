use wokflow::{module, workflow};

struct Missing(u32);
struct Output(u32);

#[module]
fn needs_missing(input: &Missing) -> Output {
    Output(input.0)
}

workflow! {
    MissingInputWorkflow { needs_missing }
}

fn main() {}
