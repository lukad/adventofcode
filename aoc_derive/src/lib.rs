use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, LitInt, parse_macro_input};

/// Registers a function as the solution for one part of a puzzle.
///
/// The year and day come from the enclosing module path, so the function
/// must live in a module like `year_2023::day12`. It takes the puzzle input
/// as `&str` and returns anything that implements `Display`.
///
/// ```ignore
/// #[part(1)]
/// fn part_one(input: &str) -> usize { ... }
/// ```
#[proc_macro_attribute]
pub fn part(attr: TokenStream, item: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(attr as LitInt);
    let part = match lit.base10_parse::<u8>() {
        Ok(1) => quote!(::aoc::Part::One),
        Ok(2) => quote!(::aoc::Part::Two),
        _ => {
            return syn::Error::new(lit.span(), "expected #[part(1)] or #[part(2)]")
                .to_compile_error()
                .into();
        }
    };

    let func = parse_macro_input!(item as ItemFn);
    let ident = &func.sig.ident;

    let result = quote! {
        #func

        const _: () = {
            fn __aoc_solve(input: &str) -> ::std::string::String {
                ::std::string::ToString::to_string(&#ident(input))
            }

            ::aoc::inventory::submit! {
                ::aoc::Solver {
                    year: ::aoc::__private::year_from_module_path(::core::module_path!()),
                    day: ::aoc::__private::day_from_module_path(::core::module_path!()),
                    part: #part,
                    module: ::core::module_path!(),
                    solve: __aoc_solve,
                }
            }
        };
    };

    result.into()
}
