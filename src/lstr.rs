mod lstr_detail {
    use quote::ToTokens;
    use syn::{ Token, parse::{ Parse, ParseStream } };
    use proc_macro2::TokenStream as TokenStream2;
    pub struct Utf32 {
        s: String,
    }
    impl Parse for Utf32 {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            let s: syn::LitStr = input.parse()?;
            return Ok(Self {
                s: s.value()
            });
        }
    }
    impl ToTokens for Utf32 {
        fn to_tokens(&self, tokens: &mut TokenStream2) {
            let s: Vec<char> = (self.s).chars().collect();
            tokens.extend(quote::quote! {
                [#(#s),*]
            })
        }
    }
}
use lstr_detail::*;
/// Example
/// ```
/// assert_eq!(utf32!("AβC"), ['A', 'β', 'C']);
/// ```
#[proc_macro]
pub fn utf32(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as Utf32);
    quote::quote!{ #c }.into()
}