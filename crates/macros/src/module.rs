//! Expansion and signature validation for `#[wokflow::module]`.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{FnArg, ItemFn, ReturnType, Signature, Type, parse_quote};

use crate::util::filter_cfg_attrs;

pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !attr.is_empty() {
        return Err(syn::Error::new_spanned(
            attr,
            "#[wokflow::module] does not accept arguments",
        ));
    }

    let item_fn: ItemFn = syn::parse2(item)?;
    validate_signature(&item_fn.sig)?;

    let input_tys = extract_input_types(&item_fn.sig)?;
    let output_ty = extract_output_type(&item_fn.sig.output)?;

    let cfg_attrs = filter_cfg_attrs(&item_fn.attrs);
    let fn_vis = &item_fn.vis;
    let fn_ident = &item_fn.sig.ident;
    // Reuse call-site spans on generated impl headers so IDEs do not multiply
    // implementation lenses on the function identifier, while keeping `enum #fn_ident`
    // anchored to the function for Go-to-Definition from `workflow!`.
    let mut marker_ident = fn_ident.clone();
    marker_ident.set_span(Span::call_site());

    let input_ty_names: Vec<String> = input_tys.iter().map(|ty| format_type(ty)).collect();
    let output_ty_name = format_type(&output_ty);

    let arg_idents: Vec<_> = (0..input_tys.len())
        .map(|idx| format_ident!("__wokflow_arg_{idx}"))
        .collect();

    let where_clause = if input_tys.is_empty() {
        quote!()
    } else {
        quote! {
            where
                #(
                    __WokflowW: ::wokflow::__private::Producer<#input_tys, Self>,
                )*
        }
    };

    Ok(quote! {
        #item_fn

        #(#cfg_attrs)*
        #[doc(hidden)]
        #[allow(non_camel_case_types, dead_code)]
        #fn_vis enum #fn_ident {}

        #(#cfg_attrs)*
        impl ::wokflow::__private::ModuleMetadata for #marker_ident {
            type Output = #output_ty;
            const INFO: ::wokflow::ModuleInfo = ::wokflow::ModuleInfo::new(
                ::core::concat!(::core::module_path!(), "::", ::core::stringify!(#fn_ident)),
                &[#(#input_ty_names),*],
                #output_ty_name,
            );
        }

        #(#cfg_attrs)*
        impl<__WokflowW> ::wokflow::__private::Dependencies<__WokflowW> for #marker_ident
        #where_clause
        {
            const DEPS: &'static [usize] = &[
                #(<__WokflowW as ::wokflow::__private::Producer<#input_tys, Self>>::MODULE_INDEX),*
            ];
        }

        #(#cfg_attrs)*
        impl<__WokflowW> ::wokflow::__private::Invoke<__WokflowW> for #marker_ident
        #where_clause
        {
            fn invoke(
                store: &mut ::wokflow::__private::ValueStore,
                slot: usize,
            ) -> ::core::result::Result<(), ::wokflow::ExecutionError> {
                #(
                    let #arg_idents: &#input_tys = store.get::<#input_tys>(
                        <__WokflowW as ::wokflow::__private::Producer<#input_tys, Self>>::MODULE_INDEX,
                    )?;
                )*
                let output: #output_ty = #fn_ident(#(#arg_idents),*);
                store.insert::<#output_ty>(slot, output)
            }
        }
    })
}

fn validate_signature(sig: &Signature) -> syn::Result<()> {
    if let Some(asyncness) = &sig.asyncness {
        return Err(syn::Error::new_spanned(
            asyncness,
            "#[wokflow::module] does not support `async` functions",
        ));
    }
    if let Some(unsafety) = &sig.unsafety {
        return Err(syn::Error::new_spanned(
            unsafety,
            "#[wokflow::module] does not support `unsafe` functions",
        ));
    }
    if let Some(abi) = &sig.abi {
        return Err(syn::Error::new_spanned(
            abi,
            "#[wokflow::module] only supports functions with the default Rust ABI",
        ));
    }
    if let Some(variadic) = &sig.variadic {
        return Err(syn::Error::new_spanned(
            variadic,
            "#[wokflow::module] does not support variadic functions",
        ));
    }
    if !sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &sig.generics,
            "#[wokflow::module] does not support generic functions",
        ));
    }
    if let Some(where_clause) = &sig.generics.where_clause {
        return Err(syn::Error::new_spanned(
            where_clause,
            "#[wokflow::module] does not support functions with a `where` clause",
        ));
    }
    Ok(())
}

fn extract_input_types(sig: &Signature) -> syn::Result<Vec<&Type>> {
    let mut input_tys = Vec::with_capacity(sig.inputs.len());
    for arg in &sig.inputs {
        match arg {
            FnArg::Receiver(receiver) => {
                return Err(syn::Error::new_spanned(
                    receiver,
                    "#[wokflow::module] does not support methods with a `self` receiver",
                ));
            }
            FnArg::Typed(pat_type) => {
                let ty = unwrap_group(&pat_type.ty);
                let Type::Reference(type_ref) = ty else {
                    return Err(syn::Error::new_spanned(
                        &pat_type.ty,
                        "#[wokflow::module] inputs must be shared references (`&T`)",
                    ));
                };
                if type_ref.mutability.is_some() {
                    return Err(syn::Error::new_spanned(
                        type_ref,
                        "#[wokflow::module] does not support mutable reference inputs (`&mut T`); use shared references (`&T`)",
                    ));
                }
                if let Some(lifetime) = &type_ref.lifetime {
                    if lifetime.ident == "static" {
                        return Err(syn::Error::new_spanned(
                            lifetime,
                            "#[wokflow::module] does not support `&'static` inputs; use an elided shared reference (`&T`)",
                        ));
                    }
                    if lifetime.ident != "_" {
                        return Err(syn::Error::new_spanned(
                            lifetime,
                            "#[wokflow::module] does not support explicit input lifetimes; use an elided shared reference (`&T`)",
                        ));
                    }
                }
                input_tys.push(type_ref.elem.as_ref());
            }
        }
    }
    Ok(input_tys)
}

fn extract_output_type(output: &ReturnType) -> syn::Result<Type> {
    match output {
        ReturnType::Default => Ok(parse_quote!(())),
        ReturnType::Type(_, ty) => {
            let inner = unwrap_group(ty);
            if matches!(inner, Type::Reference(_)) {
                return Err(syn::Error::new_spanned(
                    ty,
                    "#[wokflow::module] cannot return a borrowed reference; return an owned `'static` type",
                ));
            }
            if matches!(inner, Type::ImplTrait(_)) {
                return Err(syn::Error::new_spanned(
                    ty,
                    "#[wokflow::module] cannot return `impl Trait`; return a concrete owned `'static` type",
                ));
            }
            Ok(inner.clone())
        }
    }
}

fn unwrap_group(mut ty: &Type) -> &Type {
    while let Type::Group(group) = ty {
        ty = &group.elem;
    }
    ty
}

fn format_type(ty: &Type) -> String {
    quote!(#ty)
        .to_string()
        .replace(" :: ", "::")
        .replace(":: ", "::")
        .replace(" ::", "::")
        .replace(" < ", "<")
        .replace(" >", ">")
        .replace("< ", "<")
        .replace("( ", "(")
        .replace(" )", ")")
        .replace(" ,", ",")
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::expand;

    fn assert_rejected(
        attr: proc_macro2::TokenStream,
        item: proc_macro2::TokenStream,
        needle: &str,
    ) {
        let err = expand(attr, item).expect_err("expected signature to be rejected");
        let msg = err.to_string();
        assert!(
            msg.contains(needle),
            "expected error containing `{needle}`, got `{msg}`"
        );
    }

    #[test]
    fn rejects_attribute_arguments() {
        assert_rejected(
            quote!(foo),
            quote!(
                fn a() -> u32 {
                    1
                }
            ),
            "arguments",
        );
    }

    #[test]
    fn rejects_unsupported_function_forms() {
        assert_rejected(
            quote!(),
            quote!(
                async fn a() -> u32 {
                    1
                }
            ),
            "async",
        );
        assert_rejected(
            quote!(),
            quote!(
                unsafe fn a() -> u32 {
                    1
                }
            ),
            "unsafe",
        );
        assert_rejected(
            quote!(),
            quote!(
                extern "C" fn a() -> u32 {
                    1
                }
            ),
            "ABI",
        );
        assert_rejected(
            quote!(),
            quote!(
                unsafe extern "C" fn a(x: &u32, ...) -> u32 {
                    *x
                }
            ),
            "unsafe",
        );
        assert_rejected(
            quote!(),
            quote!(
                fn a(x: &u32, ...) -> u32 {
                    *x
                }
            ),
            "variadic",
        );
        assert_rejected(
            quote!(),
            quote!(
                fn a<T>() -> u32 {
                    1
                }
            ),
            "generic",
        );
        assert_rejected(
            quote!(),
            quote!(
                fn a() -> u32
                where
                    u32: Copy,
                {
                    1
                }
            ),
            "where",
        );
        assert_rejected(
            quote!(),
            quote!(
                fn a(&self) -> u32 {
                    1
                }
            ),
            "receiver",
        );
    }

    #[test]
    fn rejects_unsupported_inputs_and_borrowed_outputs() {
        assert_rejected(
            quote!(),
            quote!(
                fn a(x: u32) -> u32 {
                    x
                }
            ),
            "shared reference",
        );
        assert_rejected(
            quote!(),
            quote!(
                fn a(x: &mut u32) -> u32 {
                    *x
                }
            ),
            "mutable",
        );
        assert_rejected(
            quote!(),
            quote!(
                fn a(x: &'static u32) -> u32 {
                    *x
                }
            ),
            "'static",
        );
        assert_rejected(
            quote!(),
            quote!(
                fn a(x: &u32) -> &u32 {
                    x
                }
            ),
            "borrowed reference",
        );
    }

    #[test]
    fn forwards_only_cfg_and_nested_cfg_attr_to_generated_items() {
        let output = expand(
            quote!(),
            quote!(
                #[inline]
                #[cfg(feature = "alpha")]
                #[cfg_attr(all(), inline, cfg(not(target_os = "none")))]
                #[cfg_attr(test, allow(dead_code))]
                pub fn load_prices() -> Prices {
                    Prices(vec![])
                }
            ),
        )
        .expect("valid module must expand");

        let rendered = output.to_string();
        assert!(rendered.contains("pub enum load_prices"), "got: {rendered}");
        assert!(rendered.contains("ModuleMetadata"), "got: {rendered}");
        assert!(rendered.contains("Dependencies"), "got: {rendered}");
        assert!(rendered.contains("Invoke"), "got: {rendered}");

        assert_eq!(rendered.matches("# [inline]").count(), 1, "got: {rendered}");
        assert_eq!(
            rendered.matches("feature = \"alpha\"").count(),
            5,
            "expected cfg on fn + enum + 3 impls, got: {rendered}"
        );
        assert_eq!(
            rendered.matches("target_os = \"none\"").count(),
            5,
            "expected cfg_attr(cfg) on fn + enum + 3 impls, got: {rendered}"
        );
        assert_eq!(
            rendered.matches("allow (dead_code)").count(),
            1,
            "function-only cfg_attr must not be forwarded, got: {rendered}"
        );
    }

    #[test]
    fn expands_raw_identifier_module_function() {
        let output = expand(
            quote!(),
            quote!(
                pub fn r#match() -> u32 {
                    1
                }
            ),
        )
        .expect("raw-identifier module must expand");

        let rendered = output.to_string();
        assert!(rendered.contains("pub enum r#match"), "got: {rendered}");
        assert!(
            rendered.contains("ModuleMetadata for r#match"),
            "got: {rendered}"
        );
        assert!(
            rendered.contains("Dependencies < __WokflowW > for r#match"),
            "got: {rendered}"
        );
        assert!(
            rendered.contains("Invoke < __WokflowW > for r#match"),
            "got: {rendered}"
        );
    }
}
