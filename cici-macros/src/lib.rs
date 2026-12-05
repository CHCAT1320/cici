use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, LitStr};

/// Starts an async `main` as a cici coroutine.
///
/// ```
/// use cici::*;
///
/// #[cici::main("my game")]
/// async fn main() {
///     loop {
///         clear_background(BLACK);
///         next_frame().await;
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn main(args: TokenStream, item: TokenStream) -> TokenStream {
    let title = if args.is_empty() {
        None
    } else {
        Some(parse_macro_input!(args as LitStr))
    };
    let function = parse_macro_input!(item as ItemFn);
    if function.sig.asyncness.is_none() {
        return syn::Error::new_spanned(
            function.sig.fn_token,
            "cici::main requires an async fn",
        )
        .to_compile_error()
        .into();
    }
    if !function.sig.inputs.is_empty() {
        return syn::Error::new_spanned(
            &function.sig.inputs,
            "cici::main does not accept parameters",
        )
        .to_compile_error()
        .into();
    }
    let body = function.block;
    let config = match title {
        Some(title) => quote! { cici::Config::default().with_title(#title) },
        None => quote! { cici::Config::default() },
    };
    quote! {
        fn main() {
            let mut started = false;
            cici::run_with(#config, move || {
                if !started {
                    started = true;
                    cici::coroutine::start(async move #body);
                }
            });
        }
    }
    .into()
}
