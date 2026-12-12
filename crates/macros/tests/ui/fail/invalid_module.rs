use wokflow::workflow;

struct A(u32);

fn plain_unannotated() -> A {
    A(1)
}

workflow! {
    UnannotatedWorkflow { plain_unannotated }
}

workflow! {
    UnresolvedWorkflow { does_not_exist }
}

fn main() {}
