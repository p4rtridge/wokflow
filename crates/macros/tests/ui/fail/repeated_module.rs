use wokflow::{module, workflow};

struct Value(u32);
struct ConsumerOut(u32);

#[module]
fn make_value() -> Value {
    Value(1)
}

#[module]
fn consume_value(v: &Value) -> ConsumerOut {
    ConsumerOut(v.0)
}

workflow! {
    RepeatedModuleWorkflow { make_value, make_value, consume_value }
}

fn main() {}
