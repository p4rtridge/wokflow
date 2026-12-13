use wokflow::{module, workflow};

mod types {
    pub struct WrapA(pub u32);
    pub struct WrapB(pub u32);
    pub type WrapAAlias = WrapA;

    pub struct T01(pub u32);
    pub struct T02(pub u32);
    pub struct T03(pub u32);
    pub struct T04(pub u32);
    pub struct T05(pub u32);
    pub struct T06(pub u32);
    pub struct T07(pub u32);
    pub struct T08(pub u32);
    pub struct T09(pub u32);
    pub struct T10(pub u32);
    pub struct T11(pub u32);
    pub struct T12(pub u32);
    pub struct T13(pub u32);
    pub struct T14(pub u32);
    pub struct T15(pub u32);
    pub struct T16(pub u32);
    pub struct T17(pub u32);
    pub struct Sum17(pub u32);
    pub struct RawOut(pub u32);
}

mod producers {
    use wokflow::module;

    use crate::types::{WrapA, WrapB};

    #[must_use]
    #[cfg(not(target_os = "none"))]
    #[cfg_attr(all(), inline, cfg(not(target_os = "none")))]
    #[module]
    pub fn make_wrap_a() -> WrapA {
        WrapA(5)
    }

    #[module]
    pub(crate) fn make_wrap_b() -> WrapB {
        WrapB(7)
    }
}

use producers::make_wrap_a as aliased_wrap_a;

#[module]
fn make_pair(a: &types::WrapAAlias, a_again: &types::WrapA, b: &types::WrapB) -> (u32, u32) {
    (a.0 + a_again.0, b.0)
}

#[module]
fn consume_tuple((left, right): &(u32, u32)) -> Vec<u32> {
    vec![*left, *right]
}

#[module]
fn sink_unit(_values: &Vec<u32>) {}

#[cfg(target_os = "none")]
#[module]
fn disabled_by_cfg() -> u8 {
    0
}

workflow! {
    pub(crate) AliasAndAttrWorkflow {
        sink_unit,
        consume_tuple,
        make_pair,
        producers::make_wrap_b,
        aliased_wrap_a,
    }
}

macro_rules! define_typed_sources {
    ($($fn_name:ident => $ty_name:ident($val:expr)),* $(,)?) => {
        $(
            #[module]
            fn $fn_name() -> types::$ty_name {
                types::$ty_name($val)
            }
        )*
    };
}

define_typed_sources! {
    p01 => T01(1),
    p02 => T02(2),
    p03 => T03(3),
    p04 => T04(4),
    p05 => T05(5),
    p06 => T06(6),
    p07 => T07(7),
    p08 => T08(8),
    p09 => T09(9),
    p10 => T10(10),
    p11 => T11(11),
    p12 => T12(12),
    p13 => T13(13),
    p14 => T14(14),
    p15 => T15(15),
    p16 => T16(16),
    p17 => T17(17),
}

#[allow(clippy::too_many_arguments)]
#[module]
fn sum_seventeen(
    a01: &types::T01,
    a02: &types::T02,
    a03: &types::T03,
    a04: &types::T04,
    a05: &types::T05,
    a06: &types::T06,
    a07: &types::T07,
    a08: &types::T08,
    a09: &types::T09,
    a10: &types::T10,
    a11: &types::T11,
    a12: &types::T12,
    a13: &types::T13,
    a14: &types::T14,
    a15: &types::T15,
    a16: &types::T16,
    a17: &types::T17,
) -> types::Sum17 {
    types::Sum17(
        a01.0 + a02.0 + a03.0 + a04.0 + a05.0 + a06.0 + a07.0 + a08.0 + a09.0 + a10.0 + a11.0
            + a12.0 + a13.0 + a14.0 + a15.0 + a16.0 + a17.0,
    )
}

workflow! {
    pub SeventeenInputWorkflow {
        sum_seventeen,
        p01, p02, p03, p04, p05, p06, p07, p08, p09,
        p10, p11, p12, p13, p14, p15, p16, p17,
    }
}

#[module]
fn r#match() -> types::RawOut {
    types::RawOut(99)
}

workflow! {
    r#RawFlow { r#match }
}

fn main() {
    // Annotated functions remain directly callable.
    let direct_a = aliased_wrap_a();
    let direct_b = producers::make_wrap_b();
    assert_eq!(make_pair(&direct_a, &direct_a, &direct_b), (10, 7));

    assert_eq!(AliasAndAttrWorkflow::run::<Vec<u32>>().unwrap(), vec![10, 7]);
    AliasAndAttrWorkflow::run::<()>().unwrap();
    assert_eq!(SeventeenInputWorkflow::run::<types::Sum17>().unwrap().0, 153);
    assert_eq!(r#RawFlow::run::<types::RawOut>().unwrap().0, 99);
}
