use wokflow::module;

struct Data(u32);
struct Out(u32);

#[module]
fn bad_static(d: &'static Data) -> Out {
    Out(d.0)
}

fn main() {}
