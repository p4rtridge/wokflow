use wokflow::{module, workflow};

struct Produced(u32);
struct Unproduced(u32);

#[module]
fn make_produced() -> Produced {
    Produced(1)
}

workflow! {
    ValidWorkflow { make_produced }
}

fn main() {
    let _ = ValidWorkflow::plan_for::<Unproduced>();
}
