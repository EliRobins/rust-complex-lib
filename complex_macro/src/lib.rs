use proc_macro::{TokenStream, TokenTree, Delimiter};
use quote::quote;
use litrs::Literal;

const GLOBAL_DEBUG: bool = false;

macro_rules! debug {
    () => {
        if DEBUG && GLOBAL_DEBUG { println!() }
    };
    ( $s:expr ) => {
        if DEBUG && GLOBAL_DEBUG { println!($s) }
    };

    ( $s:expr, $( $x:expr ),* ) => {
        if DEBUG && GLOBAL_DEBUG { println!($s, $( $x ),*); }
    };
}

enum NumType {
    Real,
    Imag,
}

fn empty(s: &str) -> bool {
    s.chars().filter(|ch| *ch != '+' && *ch != '-' && *ch != ' ').collect::<String>() == String::new() || s.trim().ends_with('*') || s.trim().ends_with('/')
}

#[proc_macro]
pub fn complex(tokens: TokenStream) -> TokenStream {
    let parsed_complex: Result<(String, String), String> = parse_complex(tokens);
    match parsed_complex {
        Ok(complex) => {
            format_complex(complex).parse().unwrap_or(quote! {
                compile_error!("complex!: parsing failed")
            }.into())
        },
        Err(err_msg) => {
            quote! {
                compile_error!(#err_msg)
            }.into()
        }
    }
}

fn format_complex((real_part, imag_part): (String, String)) -> String {
    const DEBUG: bool = false;

    let formatted = String::from("::complex::Complex::new(") + &real_part + ", " + &imag_part + ")";

    debug!("{}", formatted);

    formatted
}

fn flush(total_num: &mut (String, String), current_num: &mut String, num_type: NumType) {
    if *current_num == String::new() {
        return;
    }

    let first_char = current_num.trim().chars().next();

    match num_type {
        NumType::Real => {
            if total_num.0 == "0.0" && first_char != Some('+') && first_char != Some('-') {
                total_num.0 += " + ";
            }

            total_num.0 += current_num;
        },
        NumType::Imag => {
            if total_num.1 == "0.0" && first_char != Some('+') && first_char != Some('-') {
                total_num.1 += " + ";
            }

            total_num.1 += current_num;
        },
    }

    *current_num = String::new();
}

fn parse_complex(tokens: TokenStream) -> Result<(String, String), String> {
    let mut total_num: (String, String) = (String::from("0.0"), String::from("0.0"));
    let mut current_num = String::new();

    const DEBUG: bool = true;
    const IMAG_UNIT: char = 'i';

    for token in tokens.into_iter() {
        match token {
            TokenTree::Ident(ident) => {
                debug!("IDENT found: {}", ident);

                if ident.to_string() != String::from(IMAG_UNIT) {
                    return Err(format!("complex!: unkown identifier {}", ident));
                }

                if empty(&current_num) {
                    current_num += "1.0";
                }

                flush(&mut total_num, &mut current_num, NumType::Imag);
                debug!("CURRENT_NUM (in ident): {}", current_num);
                debug!("TOTAL_NUM (in ident): {}, {}", total_num.0, total_num.1);
                debug!();
            },
            TokenTree::Literal(literal) => {
                debug!("LITERAL found: {}", literal);

                let literal = Literal::from(literal);
                let raw_literal: &str = literal.raw_input();
                let mut imag: bool = false;

                if raw_literal.trim().chars().filter(|ch| !ch.is_ascii_digit() && *ch != '.').collect::<String>() == String::from(IMAG_UNIT) {
                    imag = true;
                }

                let value = match literal {
                    Literal::Integer(int) => int.value::<i64>().ok_or(String::from("complex!: invalid value"))? as f64,
                    Literal::Float(float) => float.value::<f64>().ok_or(String::from("complex!: invalid value"))?,
                    _ => return Err(String::from("complex!: invalid value")),
                };

                current_num += &format!("{:?}", value);

                if imag {
                    flush(&mut total_num, &mut current_num, NumType::Imag);
                }

                debug!("CURRENT_NUM (in literal): {}", current_num);
                debug!("TOTAL_NUM (in literal): {}, {}", total_num.0, total_num.1);
                debug!();
            },
            TokenTree::Punct(punct) => {
                debug!("PUNCT found: {}", punct);

                if punct.spacing() == proc_macro::Spacing::Alone {
                    let punct_char = punct.as_char();

                    if punct_char == '+' {
                        flush(&mut total_num, &mut current_num, NumType::Real);
                        current_num += " + ";
                    } else if punct_char == '-' {
                        flush(&mut total_num, &mut current_num, NumType::Real);
                        current_num += " - ";
                    } else if punct_char == '*' {
                        current_num += " * ";
                    } else if punct_char == '/' {
                        current_num += " / ";
                    } else {
                        return Err(format!("complex!: invalid punctuation {}", punct.as_char()));
                    }
                } else {
                    return Err(format!("complex!: invalid punctuation {}", punct.as_char()));
                }

                debug!("CURRENT_NUM (in punct): {}", current_num);
                debug!("TOTAL_NUM (in punct): {}, {}", total_num.0, total_num.1);
                debug!();
            },
            TokenTree::Group(group) => {
                debug!("GROUP found: {}", group);

                if group.delimiter() != Delimiter::Brace {
                    return Err(format!("complex!: invalid delimiter {}", match group.delimiter() {
                        Delimiter::Parenthesis => "(...)",
                        Delimiter::Bracket => "[...]",
                        Delimiter::Brace => "{...}",
                        Delimiter::None => "...",
                    }))
                }

                if !empty(&current_num) {
                    current_num += " * ";
                }

                current_num += "(";
                current_num +=  &parse_braces(group.stream())?;
                current_num += " as f64)";

                debug!("CURRENT_NUM (in group): {}", current_num);
                debug!("TOTAL_NUM (in group): {}, {}", total_num.0, total_num.1);
                debug!();
            },
        }
    }

    flush(&mut total_num, &mut current_num, NumType::Real);

    debug!("TOTAL_NUM (end): {}, {}", total_num.0, total_num.1);
    debug!();

    Ok(total_num)
}

fn parse_braces(tokens: TokenStream) -> Result<String, String> {
    const DEBUG: bool = false;

    let mut value = None;

    for token in tokens.into_iter() {
        match token {
            TokenTree::Ident(ident) => {
                debug!("IDENT found: {}", ident);
                debug!();
                
                if value.is_none() {
                    value = Some(ident.to_string());
                } else {
                    return Err(format!("complex! too many identifiers {}", ident))
                }
            },
            TokenTree::Literal(literal) => {
                debug!("LITERAL found: {}", literal);
                debug!();

                return Err(format!("complex! invalid literal {}", literal))
            },
            TokenTree::Punct(punct) => {
                debug!("PUNCT found: {}", punct);
                debug!();

                return Err(format!("complex! invalid punctuation {}", punct))
            },
            TokenTree::Group(group) => {
                debug!("GROUP found: {}", group);
                debug!();

                return Err(format!("complex! invalid group {}", group))
            },
        }
    }
    
    match value {
        Some(val) => Ok(val),
        None => Err(String::from("complex!: not enough identifiers")),
    }
}
