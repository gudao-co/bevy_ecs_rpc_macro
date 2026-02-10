use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Lit, Meta, MetaNameValue};

#[proc_macro_derive(RpcObjectType, attributes(rpc_object_type))]
pub fn derive_rpc_object_type(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let type_id = match extract_u32_attr(&input, "rpc_object_type") {
        Some(id) => id,
        None => {
            return syn::Error::new_spanned(
                name,
                "RpcObjectType requires #[rpc_object_type = <u32>] attribute",
            )
            .to_compile_error()
            .into();
        }
    };

    let expanded = quote! {
        impl bevy_rpc::core::RpcObject for #name {
            fn rpc_object_type() -> u32 {
                #type_id
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(RpcVariantType, attributes(rpc_variant_type))]
pub fn derive_rpc_variant_type(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let variant_type = match extract_u32_attr(&input, "rpc_variant_type") {
        Some(id) => id,
        None => {
            return syn::Error::new_spanned(
                name,
                "RpcVariantType requires #[rpc_variant_type = <u32>] attribute",
            )
            .to_compile_error()
            .into();
        }
    };

    let expanded = quote! {
        impl bevy_rpc::core::RpcVariant for #name {
            fn rpc_variant_type() -> u32 {
                #variant_type
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(RpcEventType, attributes(rpc_event_type))]
pub fn derive_rpc_event_type(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let event_type = match extract_u32_attr(&input, "rpc_event_type") {
        Some(id) => id,
        None => {
            return syn::Error::new_spanned(
                name,
                "RpcEventType requires #[rpc_event_type = <u32>] attribute",
            )
            .to_compile_error()
            .into();
        }
    };

    let expanded = quote! {
        impl bevy_rpc::core::RpcEvent for #name {
            fn rpc_event_type() -> u32 {
                #event_type
            }
            fn rpc_event_invoke(bytes: &[u8], world: &mut bevy_ecs::prelude::World) {
                if let Ok(event) = rmp_serde::from_slice::<Self>(bytes) {
                    world.trigger(event);
                } else {
                    eprintln!("Failed to deserialize RpcEvent {}: {:?}", stringify!(#name), bytes);
                }
            }
        }
    };

    TokenStream::from(expanded)
}

fn extract_u32_attr(input: &DeriveInput, attr_name: &str) -> Option<u32> {
    for attr in &input.attrs {
        if !attr.path().is_ident(attr_name) {
            continue;
        }

        let meta = attr.meta.clone();
        if let Meta::NameValue(MetaNameValue {
            value: syn::Expr::Lit(expr_lit),
            ..
        }) = meta
        {
            if let Lit::Int(lit_int) = &expr_lit.lit {
                return lit_int.base10_parse::<u32>().ok();
            }
        }
    }
    None
}
