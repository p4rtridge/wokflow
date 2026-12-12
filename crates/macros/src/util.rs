//! Shared helper utilities for `wokflow` procedural macros.

use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Attribute, Meta, Token, parse_quote};

/// Forwards only `cfg` and `cfg_attr` attributes wrapping `cfg` so function-only
/// attributes do not break generated marker types and trait implementations.
pub(crate) fn filter_cfg_attrs(attrs: &[Attribute]) -> Vec<Attribute> {
    attrs
        .iter()
        .filter_map(|attr| filter_cfg_meta(&attr.meta).map(|meta| parse_quote!(#[#meta])))
        .collect()
}

struct CfgAttrArgs {
    predicate: Meta,
    inner: Punctuated<Meta, Token![,]>,
}

impl Parse for CfgAttrArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let predicate: Meta = input.parse()?;
        if !input.peek(Token![,]) {
            return Ok(Self {
                predicate,
                inner: Punctuated::new(),
            });
        }
        let _comma: Token![,] = input.parse()?;
        let inner = Punctuated::parse_terminated(input)?;
        Ok(Self { predicate, inner })
    }
}

fn filter_cfg_meta(meta: &Meta) -> Option<Meta> {
    if meta.path().is_ident("cfg") {
        return Some(meta.clone());
    }
    if meta.path().is_ident("cfg_attr") {
        let Meta::List(list) = meta else {
            return None;
        };
        let args = syn::parse2::<CfgAttrArgs>(list.tokens.clone()).ok()?;
        let kept: Vec<Meta> = args.inner.iter().filter_map(filter_cfg_meta).collect();
        if kept.is_empty() {
            return None;
        }
        let predicate = args.predicate;
        return Some(parse_quote!(cfg_attr(#predicate, #(#kept),*)));
    }
    None
}
