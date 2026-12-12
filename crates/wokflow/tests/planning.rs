use std::sync::atomic::{AtomicUsize, Ordering};

use wokflow::{ModuleInfo, module, workflow};

struct Prices(Vec<u64>);
type PriceAlias = Prices;
struct Subtotal(u64);
struct Shipping(u64);
#[allow(dead_code)]
struct Receipt(String);
#[allow(dead_code)]
struct AuditLog(usize);

struct WrapOne(u64);
struct WrapTwo(u64);
#[allow(dead_code)]
struct BothWraps(u64);

static LOAD_CALLS: AtomicUsize = AtomicUsize::new(0);
static SUBTOTAL_CALLS: AtomicUsize = AtomicUsize::new(0);
static SHIPPING_CALLS: AtomicUsize = AtomicUsize::new(0);
static RECEIPT_CALLS: AtomicUsize = AtomicUsize::new(0);
static AUDIT_CALLS: AtomicUsize = AtomicUsize::new(0);

fn reset_call_counts() {
    LOAD_CALLS.store(0, Ordering::SeqCst);
    SUBTOTAL_CALLS.store(0, Ordering::SeqCst);
    SHIPPING_CALLS.store(0, Ordering::SeqCst);
    RECEIPT_CALLS.store(0, Ordering::SeqCst);
    AUDIT_CALLS.store(0, Ordering::SeqCst);
}

fn assert_zero_calls() {
    assert_eq!(LOAD_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(SUBTOTAL_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(SHIPPING_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(RECEIPT_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(AUDIT_CALLS.load(Ordering::SeqCst), 0);
}

#[module]
fn load_prices() -> Prices {
    LOAD_CALLS.fetch_add(1, Ordering::SeqCst);
    Prices(vec![1000, 2000, 3000])
}

#[module]
fn subtotal(prices: &Prices) -> Subtotal {
    SUBTOTAL_CALLS.fetch_add(1, Ordering::SeqCst);
    Subtotal(prices.0.iter().sum())
}

#[module]
fn shipping(prices: &Prices) -> Shipping {
    SHIPPING_CALLS.fetch_add(1, Ordering::SeqCst);
    Shipping(if prices.0.len() >= 3 { 0 } else { 500 })
}

#[module]
fn receipt(total: &Subtotal, ship: &Shipping) -> Receipt {
    RECEIPT_CALLS.fetch_add(1, Ordering::SeqCst);
    Receipt(format!("Total: {} cents", total.0 + ship.0))
}

#[module]
fn audit(prices: &PriceAlias) -> AuditLog {
    AUDIT_CALLS.fetch_add(1, Ordering::SeqCst);
    AuditLog(prices.0.len())
}

#[module]
fn make_wrap_one() -> WrapOne {
    WrapOne(10)
}

#[module]
fn make_wrap_two() -> WrapTwo {
    WrapTwo(20)
}

#[module]
fn combine_wraps(one: &WrapOne, two: &WrapTwo) -> BothWraps {
    BothWraps(one.0 + two.0)
}

workflow! {
    PriceWorkflow { receipt, shipping, load_prices, subtotal }
}

workflow! {
    PriceWorkflowReordered { load_prices, subtotal, shipping, receipt }
}

workflow! {
    PriceWithAuditWorkflow { audit, receipt, shipping, load_prices, subtotal }
}

workflow! {
    SingleSourceWorkflow { load_prices }
}

workflow! {
    ConvergingWrapsWorkflow { combine_wraps, make_wrap_two, make_wrap_one }
}

fn short_name(info: &ModuleInfo) -> &str {
    info.name().rsplit("::").next().unwrap_or(info.name())
}

fn pos(names: &[&str], target: &str) -> usize {
    names
        .iter()
        .position(|&name| name == target)
        .expect("expected module in plan")
}

#[test]
fn whole_workflow_plan_orders_producers_before_consumers_with_zero_invocations() {
    reset_call_counts();

    let plan = PriceWorkflow::plan();
    assert_eq!(plan.indices().len(), 4);

    let mut iter = plan.modules();
    assert_eq!(iter.len(), 4);
    let mut infos = Vec::new();
    for expected_remaining in (0..4).rev() {
        let info = iter.next().expect("exact-size iterator must yield item");
        assert_eq!(iter.len(), expected_remaining);
        infos.push(info);
    }
    assert!(iter.next().is_none());

    let names: Vec<&str> = infos.iter().map(|info| short_name(info)).collect();
    assert!(pos(&names, "load_prices") < pos(&names, "subtotal"));
    assert!(pos(&names, "load_prices") < pos(&names, "shipping"));
    assert!(pos(&names, "subtotal") < pos(&names, "receipt"));
    assert!(pos(&names, "shipping") < pos(&names, "receipt"));

    // Qualified names, inputs, and output metadata.
    let load_info = infos[pos(&names, "load_prices")];
    assert!(load_info.name().ends_with("::load_prices"));
    assert!(load_info.inputs().is_empty());
    assert_eq!(load_info.output(), "Prices");

    let receipt_info = infos[pos(&names, "receipt")];
    assert!(receipt_info.name().ends_with("::receipt"));
    assert_eq!(receipt_info.inputs(), &["Subtotal", "Shipping"]);
    assert_eq!(receipt_info.output(), "Receipt");

    // Declaration-local slot indices: receipt=0, shipping=1, load_prices=2, subtotal=3.
    assert_eq!(plan.indices()[0], 2);
    assert_eq!(plan.indices()[3], 0);

    assert_zero_calls();
}

#[test]
fn target_plan_prunes_unrelated_branch_and_resolves_type_alias_with_zero_invocations() {
    reset_call_counts();

    let receipt_plan = PriceWithAuditWorkflow::plan_for::<Receipt>();
    let receipt_names: Vec<&str> = receipt_plan.modules().map(short_name).collect();
    assert_eq!(receipt_names.len(), 4);
    assert!(!receipt_names.contains(&"audit"));
    assert!(pos(&receipt_names, "load_prices") < pos(&receipt_names, "subtotal"));
    assert!(pos(&receipt_names, "load_prices") < pos(&receipt_names, "shipping"));
    assert!(pos(&receipt_names, "subtotal") < pos(&receipt_names, "receipt"));
    assert!(pos(&receipt_names, "shipping") < pos(&receipt_names, "receipt"));

    // `audit` accepts `&PriceAlias`, matching `load_prices -> Prices` by Rust type identity.
    let audit_plan = PriceWithAuditWorkflow::plan_for::<AuditLog>();
    let audit_names: Vec<&str> = audit_plan.modules().map(short_name).collect();
    assert_eq!(audit_names, vec!["load_prices", "audit"]);

    let prices_plan = PriceWithAuditWorkflow::plan_for::<Prices>();
    let prices_names: Vec<&str> = prices_plan.modules().map(short_name).collect();
    assert_eq!(prices_names, vec!["load_prices"]);

    assert_zero_calls();
}

#[test]
fn reordered_declarations_preserve_dependencies_while_updating_local_indices() {
    let plan_a = PriceWorkflow::plan();
    let plan_b = PriceWorkflowReordered::plan();

    // In PriceWorkflowReordered: load_prices=0, subtotal=1, shipping=2, receipt=3.
    assert_eq!(plan_b.indices()[0], 0);
    assert_eq!(plan_b.indices()[3], 3);
    assert_ne!(plan_a.indices(), plan_b.indices());

    let names_b: Vec<&str> = plan_b.modules().map(short_name).collect();
    assert!(pos(&names_b, "load_prices") < pos(&names_b, "subtotal"));
    assert!(pos(&names_b, "load_prices") < pos(&names_b, "shipping"));
    assert!(pos(&names_b, "subtotal") < pos(&names_b, "receipt"));
    assert!(pos(&names_b, "shipping") < pos(&names_b, "receipt"));
}

#[test]
fn single_module_and_converging_distinct_wrappers_plan_cleanly() {
    let single = SingleSourceWorkflow::plan();
    let single_names: Vec<&str> = single.modules().map(short_name).collect();
    assert_eq!(single_names, vec!["load_prices"]);

    let wraps = ConvergingWrapsWorkflow::plan();
    let wrap_names: Vec<&str> = wraps.modules().map(short_name).collect();
    assert_eq!(wrap_names.len(), 3);
    assert!(pos(&wrap_names, "make_wrap_one") < pos(&wrap_names, "combine_wraps"));
    assert!(pos(&wrap_names, "make_wrap_two") < pos(&wrap_names, "combine_wraps"));

    let only_two = ConvergingWrapsWorkflow::plan_for::<WrapTwo>();
    let only_two_names: Vec<&str> = only_two.modules().map(short_name).collect();
    assert_eq!(only_two_names, vec!["make_wrap_two"]);
}
