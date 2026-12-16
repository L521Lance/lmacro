mod detail {
    use quote::ToTokens;
    use syn::{ Token, parse::{ Parse, ParseStream, discouraged::Speculative } };
    use proc_macro2::TokenStream as TokenStream2;
    pub struct LMat {
        fformat: String,
        args: Vec<TokenStream2>,
    }
    impl Parse for LMat {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            let lit_str: syn::LitStr = input.parse()?;
            let lit: String = lit_str.value();
            let escape = if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
                (input.parse::<syn::LitStr>()?).value()
            } else {
                String::from("$")
            };
            if escape.is_empty() {
                return Err(syn::Error::new(input.span(), "Escape str cannot be empty"));
            }
            #[derive(Debug)]
            enum Token<'a> {
                Escape,
                String(&'a str),
                Rb(&'a str),
                Sb(&'a str),
                Cb(&'a str),            
            }
            enum State {
                String(usize),
                Rb(usize),
                Sb(usize),
                Cb(usize),  
            }
            let escape_bytes = escape.len();
            fn lex<'a, 'b>(lit: &'a str, escape: &'b str, escape_bytes: usize) -> Vec<Token<'a>> {
                let mut tokens: Vec<Token> = vec![];
                let mut byte_i: usize = 0;
                let mut depth: usize = 0;
                let mut state: State = State::String(0);
                let mut view: &str = &lit;
                while !view.is_empty() {
                    let ch = view.chars().next().unwrap();
                    let mut advance: usize = ch.len_utf8();
                    macro_rules! the_match {
                        (@underlying [$(($bn:ident, $bs:expr, $be:expr)),+]) => {match state {
                            State::String(s) => {
                                if view.starts_with(&escape) {
                                    advance = escape_bytes;
                                    if s != byte_i {tokens.push(Token::String(&lit[s..byte_i]))};
                                    tokens.push(Token::Escape);
                                    state = State::String(byte_i+advance);
                                } $(else if ch == $bs {
                                    if s != byte_i {tokens.push(Token::String(&lit[s..byte_i]))};
                                    state = State::$bn(byte_i+1);
                                })+
                            },
                            $(State::$bn(s) => {
                                match ch {
                                    $be if depth == 0 => {
                                        tokens.push(Token::$bn(&lit[s..byte_i]));
                                        state = State::String(byte_i + 1);
                                    },
                                    $be => depth-=1,
                                    $bs => depth+=1,
                                    _ => {}
                                }
                            })+
                        }};
                        () => {
                            the_match!(@underlying [(Rb, '(', ')'), (Sb, '[', ']'), (Cb, '{', '}')]);
                        }
                    }
                    the_match!();
                    byte_i += advance;
                    view = &view[advance..];
                }
                match state {
                    State::String(s) => {
                        tokens.push(Token::String(&lit[s..]));
                    },
                    State::Rb(s) |
                    State::Sb(s) |
                    State::Cb(s) => {
                        tokens.push(Token::String(&lit[s-1..]));
                    }
                }
                return tokens;
            }
            macro_rules! starts_with_matches {
                ($view:expr, [$($needle:pat),+]) => {('ret:{
                    let mut viter = $view.into_iter();
                    $(let next = viter.next();
                      if next.is_none() || !(matches!(next.unwrap(), $needle)) {
                          break 'ret false
                      })+
                    true
                })}
            }
            let tokens = lex(&lit, &escape, escape_bytes);
            let mut string: String = String::new();
            let mut fformat: String = String::new();
            let mut args: Vec<_> = vec![];
            let mut advance: usize;
            let mut view: &[Token] = &tokens;
            while !view.is_empty() {
                advance = 1;
                match view[0] {
                    Token::Escape => {
                        if starts_with_matches!(view, [Token::Escape, Token::Escape]) {
                            advance = 2;
                            string.push_str(&escape);
                        } else if starts_with_matches!(view, [Token::Escape, Token::Rb(_)]) {
                            advance = 2;
                            fformat.push_str("{}{}");
                            let Token::Rb(rb) = view[1] else { unreachable!() };
                            let expr: syn::Expr = syn::parse_str(rb)?;
                            args.push(quote::quote![#string]); args.push(quote::quote![#expr]);
                            string.clear();
                        } else if starts_with_matches!(view, [Token::Escape, Token::Cb(_), Token::Rb(_)]) {
                            advance = 3;
                            fformat.push_str("{}");
                            fformat.push('{');
                            let Token::Cb(cb) = view[1] else { unreachable!() };
                            fformat.push_str(cb);
                            fformat.push('}');
                            let Token::Rb(rb) = view[2] else { unreachable!() };
                            let expr: syn::Expr = syn::parse_str(rb)?;
                            args.push(quote::quote![#string]); args.push(quote::quote![#expr]);
                            string.clear();
                        } else {
                            string.push_str(&escape);
                        }
                    },
                    Token::String(s) => string.push_str(s),
                    Token::Rb(s) => {string.push('('); string.push_str(s); string.push(')');},
                    Token::Sb(s) => {string.push('['); string.push_str(s); string.push(']');},
                    Token::Cb(s) => {string.push('{'); string.push_str(s); string.push('}');},
                }
                view = &view[advance..];
            }
            if !string.is_empty() {
                fformat.push_str("{}");
                args.push(quote::quote![#string]);
            }
            Ok(Self {
                fformat,
                args
            })
        }
    }
    impl LMat {
        pub fn to_tokens(&self, formatter: TokenStream2) -> TokenStream2 {
            let fformat = &self.fformat;
            let args = &self.args;
            return quote::quote!{ #formatter ( #fformat, #(#args),* ) };
        }
    }
    pub struct LConcat {
        formats: Vec<String>,
        escape: String,
    }
    impl Parse for LConcat {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            let mut formats = vec![];
            loop {
                if let Ok(l) = input.parse::<syn::LitStr>() {formats.push(l.value())}
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                } else {
                    break;
                }
            }
            let mut escape = String::from("$");
            if input.peek(Token![$]) {
                input.parse::<Token![$]>()?;
                escape = input.parse::<syn::LitStr>()?.value();
            }
            return Ok(Self {
                formats,
                escape: escape
            });
        }
    }
    impl ToTokens for LConcat {
        fn to_tokens(&self, tokens: &mut TokenStream2) {
            let formats = &self.formats;
            let escape = &self.escape;
            let format_str = "{}".repeat(formats.len());
            tokens.extend(quote::quote! {
                format!(#format_str, #(::lmacro::lmat!(#formats, #escape)),*)
            })
        }
    }
}
use detail::*;

/// lmat!(format_literal, escape_literal="$")
/// 
/// Expression example
/// ```
/// assert_eq!(lmat!("$(1+1)"), "2");
/// ```
/// Format example
/// ```
/// assert_eq!(lmat!("0x${:X}(256)"), "0xFF");
/// ```
/// Escaping escape
/// ```
/// assert_eq!(lmat!("'$$'"), "'$'");
/// ```
/// Custom escape
/// ```
/// assert_eq!(lmat!("ESC(1+1)", "ESC"), "2");
/// ```
/// And thats it you now know how to use lmat
#[proc_macro]
pub fn lmat(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as LMat);
    c.to_tokens(quote::quote![format!]).into()
}
/// uses lmat! for print!
#[proc_macro]
pub fn lprint(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as LMat);
    c.to_tokens(quote::quote![print!]).into()
}
/// uses lmat! for println!
#[proc_macro]
pub fn lprintln(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as LMat);
    c.to_tokens(quote::quote![println!]).into()
}
/// uses lmat! for eprint!
#[proc_macro]
pub fn leprint(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as LMat);
    c.to_tokens(quote::quote![eprint!]).into()
}
/// uses lmat! for eprintln!
#[proc_macro]
pub fn leprintln(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as LMat);
    c.to_tokens(quote::quote![eprintln!]).into()
}
/// uses lmat! for write!
#[proc_macro]
pub fn lwrite(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    use detail::*;
    let c = syn::parse_macro_input!(input as LMat);
    c.to_tokens(quote::quote![write!]).into()
}
/// uses lmat! for writeln!
#[proc_macro]
pub fn lwriteln(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    use detail::*;
    let c = syn::parse_macro_input!(input as LMat);
    c.to_tokens(quote::quote![writeln!]).into()
}
/// Example
/// ```
/// assert_eq!(lconcat!("ESC(1+1)","ESC(2+1)","ESC(3+1)" $"ESC"), "234");
/// ```
#[proc_macro]
pub fn lconcat(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as LConcat);
    quote::quote!{ #c }.into()
}
/// Example
/// ```
/// assert_eq!(lconcat!("ESC(1+1)","ESC(2+1)","ESC(3+1)" $"ESC"), "234");
/// ```
#[proc_macro]
pub fn lcat(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let c = syn::parse_macro_input!(input as LConcat);
    quote::quote!{ #c }.into()
}