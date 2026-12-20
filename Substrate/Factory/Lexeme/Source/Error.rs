//! # Lexeme::Error: compile_error! rendering
//!
//! ## Contract
//!
//! - `Fn` MUST render one lexicon refusal as a `compile_error!` token stream at
//!   the macro call site.
//! - `T!`, `Local!`, `L!` and `reference!` MUST share this one refusal shape.
//!
//! ## Limits
//!
//! - Formats a message the lexicon already produced; no refusal logic here.
//! - No second error renderer.

use proc_macro::TokenStream;

use proc_macro2::Literal as Pm_Literal;

use quote::quote;

/// Render one lexicon refusal at the macro call site.
pub(crate) fn Fn(Why:String) -> TokenStream {

	let Literal = Pm_Literal::string(&Why);

	quote! { compile_error!(#Literal) }.into()
}
