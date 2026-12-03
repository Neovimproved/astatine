use std::iter;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Attribute, Data, DeriveInput, Ident, Meta, MetaList, Path, Token, Type, Variant,
    punctuated::Punctuated,
};

fn meta_list_to_error(meta_list: MetaList) -> syn::Result<(Path, TokenStream)> {
    let mut paths = meta_list
        .parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)?
        .into_iter();

    let error_type: Path = paths
        .next()
        .ok_or_else(|| syn::Error::new_spanned(meta_list, "Failed to get error type"))?;

    let error_variant = match paths.next() {
        Some(variant) => {
            if let Some(tokens) = paths.next() {
                return Err(syn::Error::new_spanned(tokens, ""));
            }

            quote! { #error_type::#variant }
        }
        None => quote! { #error_type },
    };

    Ok((error_type, error_variant))
}

struct ErrorAttrs {
    error_type: Path,
    error_variant: TokenStream,
}

impl ErrorAttrs {
    fn try_new(attrs: Vec<Attribute>) -> syn::Result<Option<Self>> {
        let mut error = None;

        for attr in attrs {
            let Meta::List(meta_list) = attr.meta else {
                continue;
            };

            if meta_list.path.is_ident("error") {
                if error.is_some() {
                    return Err(syn::Error::new_spanned(
                        meta_list,
                        "Received multiple error attributes but expected only 1",
                    ));
                }

                error = Some(meta_list_to_error(meta_list)?);
            }
        }

        if let Some((error_type, error_variant)) = error {
            Ok(Some(Self {
                error_type,
                error_variant,
            }))
        } else {
            Ok(None)
        }
    }
}

fn to_snake_case(s: &str) -> String {
    s.chars()
        .enumerate()
        .fold(String::new(), |mut s, (idx, ch)| {
            if ch.is_uppercase() {
                if idx != 0 {
                    s.push('_');
                }

                s.extend(ch.to_lowercase());
            } else {
                s.push(ch);
            }

            s
        })
}

struct VariantFieldParser<'a, I> {
    ident: &'a Ident,
    variables: TokenStream,
    return_values: TokenStream,
    types_iter: I,
    error: Option<&'a ErrorAttrs>,
}

impl<'a, I: Iterator<Item = Type> + Clone> VariantFieldParser<'a, I> {
    fn parse(self) -> TokenStream {
        let Self {
            ident,
            variables,
            return_values,
            types_iter,
            error,
        } = self;

        let snake_name = to_snake_case(&ident.to_string());
        let spaced_name = snake_name.replace('_', " ");

        let try_into_method = format_ident!("try_into_{snake_name}");
        let try_as_method = format_ident!("try_as_{snake_name}");

        let borrowed_types_iter = types_iter.clone();

        if let Some(ErrorAttrs {
            error_type,
            error_variant,
        }) = error
        {
            let body = quote! {
                match self {
                    Self::#ident #variables => Ok(#return_values),
                    kind => Err(#error_variant(#spaced_name, kind.into())),
                }
            };

            quote! {
                pub fn #try_into_method(self) -> ::std::result::Result<(#( #types_iter ),*), #error_type> {
                    #body
                }

                pub fn #try_as_method(&self) -> ::std::result::Result<(#( &#borrowed_types_iter ),*), #error_type> {
                    #body
                }
            }
        } else {
            let body = quote! {
                match self {
                    Self::#ident #variables => Some(#return_values),
                    _ => None,
                }
            };

            quote! {
                pub fn #try_into_method(self) -> ::std::option::Option<(#( #types_iter ),*)> {
                    #body
                }

                pub fn #try_as_method(&self) -> ::std::option::Option<(#( &#borrowed_types_iter ),*)> {
                    #body
                }
            }
        }
    }
}

fn variant_to_stream(variant: Variant, error: Option<&ErrorAttrs>) -> syn::Result<TokenStream> {
    let ident = &variant.ident;

    let expanded = match variant.fields {
        syn::Fields::Named(fields_named) => {
            let variable_iter = fields_named.named.iter().map(|f| &f.ident);
            let return_val_iter = variable_iter.clone();

            let variables = quote! {
                { #( #variable_iter ),* }
            };

            let return_values = quote! {
                ( #( #return_val_iter ),* )
            };

            VariantFieldParser {
                ident,
                variables,
                return_values,
                types_iter: fields_named.named.into_iter().map(|f| f.ty),
                error,
            }
            .parse()
        }
        syn::Fields::Unnamed(fields_unnamed) => {
            let variable_iter = (0..fields_unnamed.unnamed.len()).map(|n| format_ident!("_{n}"));

            let variables = quote! {
                ( #( #variable_iter ),* )
            };

            let return_values = variables.clone();

            VariantFieldParser {
                ident,
                variables,
                return_values,
                types_iter: fields_unnamed.unnamed.into_iter().map(|f| f.ty),
                error,
            }
            .parse()
        }
        syn::Fields::Unit => VariantFieldParser {
            ident,
            variables: quote! {},
            return_values: quote! { () },
            types_iter: iter::empty(),
            error,
        }
        .parse(),
    };

    Ok(expanded)
}

pub fn generate(input: DeriveInput) -> syn::Result<TokenStream> {
    let ident = &input.ident;

    let variants = match input.data {
        Data::Enum(data_enum) => data_enum.variants,
        _ => unimplemented!("Enum try as works only for enums"),
    };

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let error = ErrorAttrs::try_new(input.attrs)?;

    let recurse = variants
        .into_iter()
        .map(|variant| variant_to_stream(variant, error.as_ref()))
        .collect::<syn::Result<Vec<TokenStream>>>()?;

    let expanded = quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #( #recurse )*
        }
    };

    Ok(expanded)
}
