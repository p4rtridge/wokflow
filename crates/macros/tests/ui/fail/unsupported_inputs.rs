use wokflow::module;

struct Data(u32);
struct Out(u32);

#[module]
fn bad_owned(d: Data) -> Out {
    Out(d.0)
}

#[module]
fn bad_mut_ref(d: &mut Data) -> Out {
    Out(d.0)
}

fn main() {}
