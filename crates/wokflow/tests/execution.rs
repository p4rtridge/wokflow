use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use wokflow::{module, workflow};

#[derive(Debug, PartialEq, Eq)]
struct Prices(Vec<u64>);

#[derive(Debug, PartialEq, Eq)]
struct Subtotal(u64);

#[derive(Debug, PartialEq, Eq)]
struct Shipping(u64);

#[derive(Debug, PartialEq, Eq)]
struct Receipt(String);

#[derive(Debug, PartialEq, Eq)]
struct UnusedBranch(usize);

static PRICE_CALLS: AtomicUsize = AtomicUsize::new(0);
static SUBTOTAL_CALLS: AtomicUsize = AtomicUsize::new(0);
static SHIPPING_CALLS: AtomicUsize = AtomicUsize::new(0);
static RECEIPT_CALLS: AtomicUsize = AtomicUsize::new(0);
static UNUSED_BRANCH_CALLS: AtomicUsize = AtomicUsize::new(0);

fn reset_price_counters() {
    PRICE_CALLS.store(0, Ordering::SeqCst);
    SUBTOTAL_CALLS.store(0, Ordering::SeqCst);
    SHIPPING_CALLS.store(0, Ordering::SeqCst);
    RECEIPT_CALLS.store(0, Ordering::SeqCst);
    UNUSED_BRANCH_CALLS.store(0, Ordering::SeqCst);
}

fn price_counters() -> (usize, usize, usize, usize, usize) {
    (
        PRICE_CALLS.load(Ordering::SeqCst),
        SUBTOTAL_CALLS.load(Ordering::SeqCst),
        SHIPPING_CALLS.load(Ordering::SeqCst),
        RECEIPT_CALLS.load(Ordering::SeqCst),
        UNUSED_BRANCH_CALLS.load(Ordering::SeqCst),
    )
}

#[module]
fn load_prices() -> Prices {
    PRICE_CALLS.fetch_add(1, Ordering::SeqCst);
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
fn unused_branch(prices: &Prices) -> UnusedBranch {
    UNUSED_BRANCH_CALLS.fetch_add(1, Ordering::SeqCst);
    UnusedBranch(prices.0.len())
}

workflow! {
    PriceWorkflow { unused_branch, receipt, shipping, load_prices, subtotal }
}

workflow! {
    PriceWorkflowPermuted { load_prices, subtotal, shipping, receipt, unused_branch }
}

#[test]
fn price_workflow_runs_selected_modules_once_skips_unrelated_and_runs_afresh() {
    reset_price_counters();

    let first = PriceWorkflow::run::<Receipt>().expect("first run must succeed");
    assert_eq!(first, Receipt("Total: 6000 cents".to_owned()));
    assert_eq!(price_counters(), (1, 1, 1, 1, 0));

    let second = PriceWorkflow::run::<Receipt>().expect("second run must succeed");
    assert_eq!(second, Receipt("Total: 6000 cents".to_owned()));
    assert_eq!(price_counters(), (2, 2, 2, 2, 0));

    let permuted = PriceWorkflowPermuted::run::<Receipt>().expect("permuted run must succeed");
    assert_eq!(permuted, first);
    assert_eq!(price_counters(), (3, 3, 3, 3, 0));
}

// Non-Clone, !Send, !Sync value shared across multiple branches and repeated &T inputs.
struct LocalResource {
    cell: Rc<Cell<u32>>,
}

struct BranchOneAddr(usize);
struct BranchTwoAddrs(usize, usize);

struct BorrowProof {
    branch_one: usize,
    branch_two_first: usize,
    branch_two_second: usize,
    value: u32,
}

#[module]
fn make_local_resource() -> LocalResource {
    LocalResource {
        cell: Rc::new(Cell::new(77)),
    }
}

#[module]
fn observe_once(res: &LocalResource) -> BranchOneAddr {
    BranchOneAddr(std::ptr::from_ref(res) as usize)
}

#[module]
fn observe_repeated(first: &LocalResource, second: &LocalResource) -> BranchTwoAddrs {
    assert!(std::ptr::eq(first, second));
    BranchTwoAddrs(
        std::ptr::from_ref(first) as usize,
        std::ptr::from_ref(second) as usize,
    )
}

#[module]
fn summarize_borrows(
    res: &LocalResource,
    one: &BranchOneAddr,
    two: &BranchTwoAddrs,
) -> BorrowProof {
    let addr = std::ptr::from_ref(res) as usize;
    assert_eq!(addr, one.0);
    assert_eq!(addr, two.0);
    assert_eq!(addr, two.1);
    BorrowProof {
        branch_one: one.0,
        branch_two_first: two.0,
        branch_two_second: two.1,
        value: res.cell.get(),
    }
}

workflow! {
    SharedBorrowWorkflow {
        summarize_borrows,
        observe_repeated,
        observe_once,
        make_local_resource,
    }
}

#[test]
fn non_clone_non_send_non_sync_is_shared_by_reference_and_moved_when_target() {
    let proof = SharedBorrowWorkflow::run::<BorrowProof>().expect("borrow workflow must succeed");
    assert_eq!(proof.branch_one, proof.branch_two_first);
    assert_eq!(proof.branch_one, proof.branch_two_second);
    assert_eq!(proof.value, 77);

    let owned = SharedBorrowWorkflow::run::<LocalResource>().expect("target move must succeed");
    assert_eq!(owned.cell.get(), 77);
}

// Arity (0, 1, 2, 3, 8, 17), tuple destructuring, generic/tuple/unit outputs, and Result as data.
macro_rules! define_sources {
    ($($fn_name:ident => $ty_name:ident($val:expr)),* $(,)?) => {
        $(
            struct $ty_name(u32);

            #[module]
            fn $fn_name() -> $ty_name {
                $ty_name($val)
            }
        )*
    };
}

define_sources! {
    make_01 => V01(1),
    make_02 => V02(2),
    make_03 => V03(3),
    make_04 => V04(4),
    make_05 => V05(5),
    make_06 => V06(6),
    make_07 => V07(7),
    make_08 => V08(8),
    make_09 => V09(9),
    make_10 => V10(10),
    make_11 => V11(11),
    make_12 => V12(12),
    make_13 => V13(13),
    make_14 => V14(14),
    make_15 => V15(15),
    make_16 => V16(16),
    make_17 => V17(17),
}

struct Sum3(u32);
struct Sum8(u32);
struct Sum17(u32);

#[module]
fn sum_three(a: &V01, b: &V02, c: &V03) -> Sum3 {
    Sum3(a.0 + b.0 + c.0)
}

#[allow(clippy::too_many_arguments)]
#[module]
fn sum_eight(
    a1: &V01,
    a2: &V02,
    a3: &V03,
    a4: &V04,
    a5: &V05,
    a6: &V06,
    a7: &V07,
    a8: &V08,
) -> Sum8 {
    Sum8(a1.0 + a2.0 + a3.0 + a4.0 + a5.0 + a6.0 + a7.0 + a8.0)
}

#[allow(clippy::too_many_arguments)]
#[module]
fn sum_seventeen(
    a01: &V01,
    a02: &V02,
    a03: &V03,
    a04: &V04,
    a05: &V05,
    a06: &V06,
    a07: &V07,
    a08: &V08,
    a09: &V09,
    a10: &V10,
    a11: &V11,
    a12: &V12,
    a13: &V13,
    a14: &V14,
    a15: &V15,
    a16: &V16,
    a17: &V17,
) -> Sum17 {
    Sum17(
        a01.0
            + a02.0
            + a03.0
            + a04.0
            + a05.0
            + a06.0
            + a07.0
            + a08.0
            + a09.0
            + a10.0
            + a11.0
            + a12.0
            + a13.0
            + a14.0
            + a15.0
            + a16.0
            + a17.0,
    )
}

#[module]
fn make_tuple(s3: &Sum3, s8: &Sum8) -> (u32, u32) {
    (s3.0, s8.0)
}

#[module]
fn destructure_tuple((first, second): &(u32, u32), s17: &Sum17) -> Vec<u32> {
    vec![*first, *second, s17.0]
}

#[allow(clippy::ptr_arg)]
#[module]
fn unit_sink(_vec: &Vec<u32>) {}

#[allow(clippy::ptr_arg)]
#[module]
fn produce_result_err(vals: &Vec<u32>) -> Result<u32, &'static str> {
    if vals.len() == 3 {
        Err("ordinary data error")
    } else {
        Ok(0)
    }
}

#[module]
fn consume_result_data(res: &Result<u32, &'static str>) -> String {
    match res {
        Ok(val) => format!("ok:{val}"),
        Err(msg) => format!("saw-err:{msg}"),
    }
}

workflow! {
    RichSignaturesWorkflow {
        consume_result_data,
        produce_result_err,
        unit_sink,
        destructure_tuple,
        make_tuple,
        sum_seventeen,
        sum_eight,
        sum_three,
        make_01, make_02, make_03, make_04, make_05, make_06, make_07, make_08, make_09,
        make_10, make_11, make_12, make_13, make_14, make_15, make_16, make_17,
    }
}

#[test]
fn supports_many_inputs_tuple_destructuring_unit_and_result_as_ordinary_data() {
    assert_eq!(RichSignaturesWorkflow::run::<Sum3>().unwrap().0, 6);
    assert_eq!(RichSignaturesWorkflow::run::<Sum8>().unwrap().0, 36);
    assert_eq!(RichSignaturesWorkflow::run::<Sum17>().unwrap().0, 153);
    assert_eq!(
        RichSignaturesWorkflow::run::<Vec<u32>>().unwrap(),
        vec![6, 36, 153]
    );
    RichSignaturesWorkflow::run::<()>().unwrap();
    assert_eq!(
        RichSignaturesWorkflow::run::<Result<u32, &'static str>>().unwrap(),
        Err("ordinary data error")
    );
    assert_eq!(
        RichSignaturesWorkflow::run::<String>().unwrap(),
        "saw-err:ordinary data error"
    );
}

struct Boom;

#[module]
fn panicking_module() -> Boom {
    panic!("user module exploded");
}

workflow! {
    PanicWorkflow { panicking_module }
}

#[test]
#[should_panic(expected = "user module exploded")]
fn user_module_panic_propagates_normally() {
    let _ = PanicWorkflow::run::<Boom>();
}
