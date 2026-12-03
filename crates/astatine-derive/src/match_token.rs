use std::ops::Deref;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Arm, Expr, Token, parse::Parse};

struct MatchTokenArm {
    pat: Arm,
    comma: Token![,],
    body: Expr,
}
//
// impl Parse for MatchTokenArm {
//     fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
//         Ok(Self {
//             arm: input.parse()?,
//             comma: input.parse()?,
//         })
//     }
// }
//
// impl ToTokens for MatchTokenArm {
//     fn to_tokens(&self, tokens: &mut TokenStream) {
//         self.arm.to_tokens(tokens);
//         self.comma.to_tokens(tokens);
//     }
// }

struct MatchTokenArms(Vec<Arm>);

impl Parse for MatchTokenArms {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut arms = vec![];

        while !input.is_empty() {
            arms.push(input.parse()?);
        }

        Ok(Self(arms))
    }
}

impl Deref for MatchTokenArms {
    type Target = [Arm];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub fn generate(input: TokenStream) -> syn::Result<TokenStream> {
    let match_tokens: MatchTokenArms = syn::parse2(input)?;

    Ok(quote! {
        #( #match_tokens, )*
        _ => todo!(),
    })
}
