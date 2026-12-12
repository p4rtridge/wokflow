//! Procedural macros for `wokflow`.

mod module;
mod util;
mod workflow;

use proc_macro::TokenStream;

/// Marks a synchronous Rust free function as a `wokflow` DAG module.
#[proc_macro_attribute]
pub fn module(attr: TokenStream, item: TokenStream) -> TokenStream {
    match module::expand(attr.into(), item.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.into_compile_error().into(),
    }
}

/// Declares a statically validated compile-time DAG workflow.
#[proc_macro]
pub fn workflow(input: TokenStream) -> TokenStream {
    match workflow::expand(input.into()) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.into_compile_error().into(),
    }
}
