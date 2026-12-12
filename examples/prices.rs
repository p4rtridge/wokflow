use wokflow::{module, workflow};

struct Prices(Vec<u64>);
struct Subtotal(u64);
struct Shipping(u64);

#[derive(Debug, PartialEq, Eq)]
struct Receipt(String);

#[module]
fn load_prices() -> Prices {
    Prices(vec![1000, 2000, 3000])
}

#[module]
fn subtotal(prices: &Prices) -> Subtotal {
    Subtotal(prices.0.iter().sum())
}

#[module]
fn shipping(prices: &Prices) -> Shipping {
    Shipping(if prices.0.len() >= 3 { 0 } else { 500 })
}

#[module]
fn receipt(total: &Subtotal, ship: &Shipping) -> Receipt {
    Receipt(format!("Total: {} cents", total.0 + ship.0))
}

workflow! {
    PriceWorkflow {
        receipt,
        shipping,
        load_prices,
        subtotal,
    }
}

fn main() {
    println!("Whole workflow plan:");
    for info in PriceWorkflow::plan().modules() {
        println!(
            "  {}({:?}) -> {}",
            info.name(),
            info.inputs(),
            info.output()
        );
    }

    let receipt = PriceWorkflow::run::<Receipt>().expect("compiled workflow execution failed");
    assert_eq!(receipt, Receipt("Total: 6000 cents".to_owned()));
    println!("{}", receipt.0);
}
