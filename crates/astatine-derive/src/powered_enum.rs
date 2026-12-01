use proc_macro2::TokenStream;
use quote::quote;
use syn::{AttrStyle, Data, DeriveInput, Expr, Lit, Meta};

pub fn generate(input: DeriveInput) -> syn::Result<TokenStream> {
    let data = match input.data {
        Data::Enum(data_enum) => data_enum,
        _ => unimplemented!("You must use an enum for the PoweredEnum macro"),
    };

    let name = input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let variants = data.variants.into_iter().map(|var| {
        let variant_name = var.ident;
        let attrs = var.attrs;
        let mut power: Option<usize> = None;

        for attr in attrs {
            let AttrStyle::Outer = attr.style else {
                continue;
            };

            let Meta::NameValue(name_value) = attr.meta else {
                continue;
            };

            let mut segments = name_value.path.segments.into_iter();

            let Some(name) = segments.next() else {
                continue;
            };

            if name.ident != "power" {
                continue;
            }

            let Expr::Lit(literal) = name_value.value else {
                panic!(
                    "Invalid power value for {variant_name}. You must enter an unsigned integer"
                );
            };

            let Lit::Int(value) = literal.lit else {
                panic!(
                    "Invalid power value for {variant_name}. You must enter an unsigned integer"
                );
            };

            power = Some(
                value
                    .base10_parse::<usize>()
                    .expect("Failed to parse power"),
            );
        }

        if power.is_none() {
            panic!("{variant_name} must have a power attribute");
        }

        quote! { #variant_name => #power }
    });

    let stream = quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            pub fn binding_power(&self) -> usize {
                match self {
                    #( Self::#variants, )*
                }
            }
        }
    };

    Ok(stream)
}
