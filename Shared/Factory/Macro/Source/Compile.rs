//! # FactoryMacro::Compile: shared table and compile-error helpers
//!
//! ## What this is
//!
//! Compiles the shared `Factory/Source/Definition.rs` block through `Factory`
//! and turns lexicon errors into `compile_error!` token streams.
//!
//! ## Why it exists
//!
//! `T!` and `reference!` share one table loader and one refusal shape; keeping
//! them here leaves the crate root as the thin proc-macro surface.
//!
//! ## What it refuses
//!
//! Nothing beyond `Factory::Global::Compile`; a bad definition is a build
//! failure, not a call-site refusal.

use proc_macro::TokenStream;
use proc_macro2::Literal as Pm_Literal;
use quote::quote;

/// Compile the shared lexicon from its definition file.
pub(crate) fn Global_Table() -> Result<Lexicon::Table::Table, String> {
	Ok(Factory::Global::Compile())
}

/// Render one lexicon refusal at the macro call site.
pub(crate) fn Error(Why:String) -> TokenStream {
	let Literal = Pm_Literal::string(&Why);

	quote! { compile_error!(#Literal) }.into()
}
