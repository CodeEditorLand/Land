//! # FactoryMacro::Error: compile_error! rendering
//!
//! ## What this is
//!
//! Renders one lexicon refusal as a `compile_error!` token stream at the
//! macro call site.
//!
//! ## Why it exists
//!
//! `T!`, `Local!`, `L!` and `reference!` share one refusal shape; keeping it
//! here leaves each macro entry point to its own parsing/expansion concern.
//!
//! ## What it refuses
//!
//! Nothing: it only formats a message the lexicon already produced.

use proc_macro::TokenStream;
use proc_macro2::Literal as Pm_Literal;
use quote::quote;

/// Render one lexicon refusal at the macro call site.
pub(crate) fn Fn(Why:String) -> TokenStream {
	let Literal = Pm_Literal::string(&Why);

	quote! { compile_error!(#Literal) }.into()
}
