use wokflow::{module, workflow};

struct Shared(u32);
type SharedAlias = Shared;
struct ConsumerOut(u32);

#[module]
fn first_producer() -> Shared {
    Shared(1)
}

#[module]
fn second_producer() -> Shared {
    Shared(2)
}

#[module]
fn alias_producer() -> SharedAlias {
    Shared(3)
}

#[module]
fn consume_shared(s: &Shared) -> ConsumerOut {
    ConsumerOut(s.0)
}

workflow! {
    DirectDuplicateWorkflow { first_producer, second_producer, consume_shared }
}

workflow! {
    AliasDuplicateWorkflow { first_producer, alias_producer, consume_shared }
}

fn main() {}
