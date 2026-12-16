//! # FactoryMacro::Define: compile a local `L!` block into a wrapper
//!
//! ## What this is
//!
//! Parses and folds a local `L! { local V ... }` block with `Lexicon` and
//! emits the forwarding `macro_rules! V` wrapper.
//!
//! ## Why it exists
//!
//! The local macro name is derived from the block (`local V` -> `V!`); the
//! wrapper forwards every invocation to `FactoryMacro::Local!`, which stamps
//! call-site spans and expands through the same engine as `T!`.
//!
//! ## What it refuses
//!
//! - A non-local `L!` block (the shared lexicon lives in
//!   `Factory::Definition`).
//! - A block that fails the `Lexicon` definition grammar or fold.

use proc_macro2::{
	Ident as Pm_Ident,
	Punct as Pm_Punct,
	Spacing as Pm_Spacing,
	Span,
	TokenStream as Stream,
};
use quote::quote;
use Lexicon::Piece::Piece;

/// Compile a local block into a forwarding wrapper token stream.
pub(crate) fn Fn(Pieces:&[Piece]) -> Result<Stream, String> {
	let Block = Lexicon::Block::Fn(Pieces)?;

	if !Block.Local {
		return Err(String::from(
			"FactoryMacro::L! accepts only `L! { local ... }`; the shared \
			 lexicon lives in Factory::Definition",
		));
	}

	let Table = Lexicon::Table::From_Block(Block)?;

	let Macro_Name =
		Pm_Ident::new(Table.Name.as_deref().unwrap_or("T"), Span::call_site());

	let Tokens = Pm_Ident::new("Tokens", Span::call_site());

	let Dollar = Pm_Punct::new('$', Pm_Spacing::Alone);

	Ok(quote! {
		#[allow(unused_macros)]
		macro_rules! #Macro_Name {
			( #Dollar ( #Dollar #Tokens : tt ) * ) => {
				::FactoryMacro::Local!( #Macro_Name , #Dollar ( #Dollar #Tokens ) * )
			};
		}
	})
}
