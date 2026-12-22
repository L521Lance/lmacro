mod llogic_detail {
    use quote::ToTokens;
    use syn::{ parse::{ Parse, ParseStream } };
    use proc_macro2::TokenStream as TokenStream2;
pub struct IfElses {
    if1: (syn::Expr, syn::Expr),
    ifs: Vec<(syn::Expr, syn::Expr)>,
    el: Option<syn::Expr>,
}

    impl Parse for IfElses {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            let con: syn::Expr = input.parse()?;
            input.parse::<syn::Token![=>]>()?;
            let expr: syn::Expr = input.parse()?;
            _=input.parse::<Option<syn::Token![,]>>()?;
            let if1 = (con, expr);
            let mut ifs = vec![];
            let mut el = None;
            loop {
                if input.is_empty() {
                    break;
                }
                if input.peek(syn::Token![else]) {
                    input.parse::<syn::Token![else]>()?;
                    _=input.parse::<Option<syn::Token![=>]>>()?;
                    el = Some(input.parse()?);
                    _=input.parse::<Option<syn::Token![,]>>()?;
                    break;
                }
                let con: syn::Expr = input.parse()?;
                _=input.parse::<Option<syn::Token![=>]>>()?;
                let expr: syn::Expr = input.parse()?;
                _=input.parse::<Option<syn::Token![,]>>()?;
                
                ifs.push((con, expr));
            }
            if !input.is_empty() {
                return Err(input.error("Unexpected tokens"));
            }
            Ok(Self {
                if1,
                ifs,
                el
            })
        }
    }
    impl ToTokens for IfElses {
        fn to_tokens(&self, tokens: &mut TokenStream2) {
            let (if_con1, if_expr1) = &self.if1;
            let ifs = self.ifs.iter().map(|(con, expr)| {
                quote::quote! {
                    else if #con {
                        #expr
                    }
                }
            });
            let el = self.el.as_ref().map(|el| {
                quote::quote! {
                    else {
                        #el
                    }
                }
            });
            tokens.extend(quote::quote! {
                if #if_con1 {
                    #if_expr1
                }
                #(#ifs)*
                #el
            });
        }
    }
}
use llogic_detail::*;
/// Example
/// ```
/// let x = 1;
/// assert_eq!(if_elses!(
///     x == 0 => {
///         "x is 0"
///     },
///     x == 1 => {
///         "x is 1"
///     },
/// ), "x is 1");
/// let y = 10;
/// assert_eq!(if_elses!(
///     y == 0 => {
///         "y is 0"
///     },
///     y == 1 => {
///         "y is 1"
///     },
///     else => {
///         "y is something else"
///     },
/// ), "y is something else");
/// ```
#[proc_macro]
pub fn if_elses(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as IfElses);
    quote::quote!{ #c }.into()
}