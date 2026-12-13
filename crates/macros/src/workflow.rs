//! Expansion and validation for `wokflow::workflow!`.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Ident, Path, Token, Visibility, braced};

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let decl: WorkflowDecl = syn::parse2(input)?;
    let vis = &decl.vis;
    let name = &decl.name;
    let name_str = name.to_string();
    // Anchor only `struct #name` to the user's span so IDE macro descent does
    // not multiply implementation counts across every generated impl block.
    let mut internal_name = name.clone();
    internal_name.set_span(Span::call_site());

    if decl.modules.is_empty() {
        return Err(syn::Error::new(
            name.span(),
            format!("workflow `{name_str}` is empty; declare at least one module"),
        ));
    }

    let mod_paths: Vec<&Path> = decl.modules.iter().collect();
    let count = mod_paths.len();
    let indices: Vec<usize> = (0..count).collect();

    let disconnected_msg = format!(
        "workflow `{name_str}` is disconnected: all declared modules must form a single weakly connected graph"
    );
    let cycle_msgs: Vec<String> = mod_paths
        .iter()
        .map(|path| {
            let mod_display = format_path(path);
            format!("workflow `{name_str}` contains a dependency cycle involving `{mod_display}`")
        })
        .collect();
    let generic_cycle_msg = format!("workflow `{name_str}` contains a dependency cycle");

    Ok(quote! {
        #[allow(dead_code)]
        #vis struct #name;

        #(
            impl<__WokflowConsumer>
                ::wokflow::__private::Producer<
                    <#mod_paths as ::wokflow::__private::ModuleMetadata>::Output,
                    __WokflowConsumer,
                > for #internal_name
            {
                const MODULE_INDEX: usize = #indices;
            }
        )*

        impl ::wokflow::__private::CompiledWorkflow for #internal_name {
            const NAME: &'static str = #name_str;
            const MODULES: &'static [::wokflow::ModuleInfo] = &[
                #(<#mod_paths as ::wokflow::__private::ModuleMetadata>::INFO),*
            ];
        }

        impl ::wokflow::__private::OrderAccess<#count> for #internal_name {
            const DEPS: [&'static [usize]; #count] = [
                #(<#mod_paths as ::wokflow::__private::Dependencies<Self>>::DEPS),*
            ];
        }

        impl ::wokflow::__private::ExecutableWorkflow for #internal_name {
            const INVOKERS: &'static [::wokflow::__private::Invoker] = &[
                #(<#mod_paths as ::wokflow::__private::Invoke<Self>>::invoke),*
            ];
        }

        const _: () = {
            let _ = <#internal_name as ::wokflow::__private::ExecutableWorkflow>::INVOKERS;
            if let ::core::option::Option::Some(cycle_idx) =
                <#internal_name as ::wokflow::__private::OrderAccess<#count>>::COMPILE_RESULT
                    .cycle_node
            {
                match cycle_idx {
                    #(
                        #indices => ::core::panic!(#cycle_msgs),
                    )*
                    _ => ::core::panic!(#generic_cycle_msg),
                }
            }
            if !::wokflow::__private::is_connected(
                &<#internal_name as ::wokflow::__private::OrderAccess<#count>>::DEPS,
            ) {
                ::core::panic!(#disconnected_msg);
            }
        };

        impl #internal_name {
            const __WOKFLOW_WHOLE_PLAN: ::wokflow::Plan<#count> = ::wokflow::Plan::new(
                <Self as ::wokflow::__private::OrderAccess<#count>>::WHOLE_ORDER,
                #count,
                <Self as ::wokflow::__private::CompiledWorkflow>::MODULES,
            );

            #[allow(dead_code)]
            pub fn plan() -> &'static ::wokflow::Plan<#count> {
                &Self::__WOKFLOW_WHOLE_PLAN
            }

            #[allow(dead_code)]
            pub fn plan_for<Output: 'static>() -> &'static ::wokflow::Plan<#count>
            where
                Self: ::wokflow::__private::Producer<Output>,
            {
                <Self as ::wokflow::__private::TargetPlan<Output, #count>>::TARGET_PLAN_REF
            }

            #[allow(dead_code)]
            pub fn run<Output: 'static>() -> ::core::result::Result<Output, ::wokflow::ExecutionError>
            where
                Self: ::wokflow::__private::Producer<Output>,
            {
                ::wokflow::__private::run_workflow::<Self, Output, #count>()
            }
        }
    })
}

struct WorkflowDecl {
    vis: Visibility,
    name: Ident,
    modules: Punctuated<Path, Token![,]>,
}

impl Parse for WorkflowDecl {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let vis: Visibility = input.parse()?;
        let name: Ident = input.parse()?;
        let content;
        braced!(content in input);
        let modules = Punctuated::parse_terminated(&content)?;
        if !input.is_empty() {
            return Err(input.error("unexpected tokens after workflow declaration"));
        }
        Ok(Self { vis, name, modules })
    }
}

fn format_path(path: &Path) -> String {
    let mut out = String::new();
    if path.leading_colon.is_some() {
        out.push_str("::");
    }
    for (idx, seg) in path.segments.iter().enumerate() {
        if idx > 0 {
            out.push_str("::");
        }
        out.push_str(&seg.ident.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::expand;

    #[test]
    fn rejects_empty_workflow_naming_it() {
        let err = expand(quote!(pub EmptyFlow {})).expect_err("empty workflow must fail");
        let msg = err.to_string();
        assert!(msg.contains("EmptyFlow"), "got: {msg}");
        assert!(msg.contains("empty"), "got: {msg}");
    }

    #[test]
    fn rejects_invalid_syntax() {
        assert!(expand(quote!(pub MissingBraces)).is_err());
        assert!(expand(quote!(Name { a } trailing)).is_err());
    }

    #[test]
    fn expands_visibility_paths_trailing_comma_and_eager_guards() {
        let output = expand(quote! {
            pub(crate) PriceWorkflow {
                receipt,
                nested::load_prices,
                subtotal,
            }
        })
        .expect("valid workflow declaration must expand");

        let rendered = output.to_string();
        assert!(
            rendered.contains("pub (crate) struct PriceWorkflow"),
            "got: {rendered}"
        );
        assert!(rendered.contains("Producer"), "got: {rendered}");
        assert!(rendered.contains("CompiledWorkflow"), "got: {rendered}");
        assert!(rendered.contains("OrderAccess"), "got: {rendered}");
        assert!(rendered.contains("ExecutableWorkflow"), "got: {rendered}");
        assert!(rendered.contains("const _ : ()"), "got: {rendered}");
        assert!(rendered.contains("is_connected"), "got: {rendered}");
        assert!(rendered.contains("cycle_node"), "got: {rendered}");
        assert!(rendered.contains("nested::load_prices"), "got: {rendered}");
        assert!(rendered.contains("pub fn plan"), "got: {rendered}");
        assert!(rendered.contains("pub fn plan_for"), "got: {rendered}");
        assert!(rendered.contains("pub fn run"), "got: {rendered}");
    }

    #[test]
    fn expands_private_workflow_without_trailing_comma() {
        let output = expand(quote! {
            PrivateFlow { single_mod }
        })
        .expect("private single-module workflow must expand");

        let rendered = output.to_string();
        assert!(rendered.contains("struct PrivateFlow"), "got: {rendered}");
        assert!(
            !rendered.contains("pub struct PrivateFlow"),
            "got: {rendered}"
        );
    }

    #[test]
    fn uses_self_in_trait_impls_and_supports_raw_identifiers() {
        let output = expand(quote! {
            r#RawFlow { r#match }
        })
        .expect("raw-identifier workflow must expand");

        let rendered = output.to_string();
        assert!(rendered.contains("struct r#RawFlow"), "got: {rendered}");
        assert!(
            rendered.contains("Dependencies < Self >"),
            "expected OrderAccess to reference Dependencies<Self>, got: {rendered}"
        );
        assert!(
            rendered.contains("Invoke < Self >"),
            "expected ExecutableWorkflow to reference Invoke<Self>, got: {rendered}"
        );
    }
}
