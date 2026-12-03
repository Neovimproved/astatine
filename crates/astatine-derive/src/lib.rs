use syn::{DeriveInput, parse_macro_input};

mod enum_try;
mod match_token;
mod powered_enum;

#[proc_macro_derive(EnumTry, attributes(error, parent))]
pub fn enum_try(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    enum_try::generate(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(PoweredEnum, attributes(power))]
pub fn powered_enum(token_stream: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(token_stream as DeriveInput);
    powered_enum::generate(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro]
pub fn match_token(token_stream: proc_macro::TokenStream) -> proc_macro::TokenStream {
    match_token::generate(token_stream.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
