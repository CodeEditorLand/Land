//! # Lexeme::Define: compile a local `L!` block into a wrapper
//!
//! ## Contract
//!
//! - A local `L! { local V ... }` block MUST parse and fold with `Lexical` and
//!   emit the forwarding `macro_rules! V` wrapper to `Lexeme::Local!`.
//! - A non-local `L!` block or a block failing the `Lexical` grammar/fold MUST
//!   be refused.
//!
//! ## Limits
//!
//! - The local macro name is derived from the block (`local V` -> `V!`).
//! - The shared lexicon lives in `Factory::Definition`, not here.

/// Compile a local block into a forwarding wrapper token stream.
pub(crate) fn Fn(Pieces: &[Piece]) -> Result<Stream, String> {
	let Block = Lexical::Declare::Block::Fn::Fn(Pieces)?;

	if !Block.Body.Local {
		return Err(String::from(
			"Lexeme::L! accepts only `L! { local ... }`; the shared lexicon \
			 lives in Factory::Definition",
		));
	}

	let Table = Lexical::Pipeline::Table::From_Block::Fn(Block)?;

	let Macro_Name = Pm_Ident::new(
		Table.Body.Name.as_deref().unwrap_or("T"),
		Span::call_site(),
	);

	let Tokens = Pm_Ident::new("Tokens", Span::call_site());

	let Dollar = Pm_Punct::new('$', Pm_Spacing::Alone);

	Ok(quote! {
		#[allow(unused_macros)]
		macro_rules! #Macro_Name {
			( #Dollar ( #Dollar #Tokens : tt ) * ) => {
				Lexeme::Local!( #Macro_Name , #Dollar ( #Dollar #Tokens ) * )
			};
		}
	})
}

use proc_macro2::{
	Ident as Pm_Ident,
	Punct as Pm_Punct,
	Spacing as Pm_Spacing,
	Span,
	TokenStream as Stream,
};
use quote::quote;
use Lexical::Lexeme::Piece::LexemePiece as Piece;
