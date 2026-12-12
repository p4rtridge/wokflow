use wokflow::module;

struct Data(u32);

#[module]
async fn bad_async() -> Data {
    Data(1)
}

#[module]
unsafe fn bad_unsafe() -> Data {
    Data(1)
}

#[module]
extern "C" fn bad_abi() -> Data {
    Data(1)
}

#[module]
fn bad_variadic(d: &Data, _: ...) -> Data {
    Data(d.0)
}

#[module]
fn bad_generic<T>() -> Data {
    Data(1)
}

#[module]
fn bad_where() -> Data
where
    Data: Sized,
{
    Data(1)
}

#[module]
fn bad_borrowed_return(d: &Data) -> &Data {
    d
}

struct Holder;

impl Holder {
    #[module]
    fn bad_receiver(&self) -> Data {
        Data(1)
    }
}

fn main() {}
