use wokflow::{module, workflow};

struct MissingRoot(u32);
struct Middle(u32);
struct Leaf(u32);

#[module]
fn make_middle(root: &MissingRoot) -> Middle {
    Middle(root.0)
}

#[module]
fn make_leaf(mid: &Middle) -> Leaf {
    Leaf(mid.0)
}

workflow! {
    MissingTransitiveWorkflow { make_leaf, make_middle }
}

fn main() {}
