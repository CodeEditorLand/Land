//! # Factory::Declaration::All: every declaration in one source
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Result<Vec<Declaration::FactoryDeclaration>, String>`:
//!   every `Declare!` block in one source string, in source order.
//!
//! ## Limits
//!
//! - A lexing failure is returned with the lexer's message.

/// Every `Declare!` block in one source string, in source order.
pub fn Fn(Source: &str) -> Result<Vec<super::FactoryDeclaration>, String> {
	let Stream =
		Source.parse::<Stream>().map_err(|Why| format!("lex error: {Why}"))?;

	let mut Groups: Vec<Pm_Group> = Vec::new();

	super::Collect::Fn(&Stream, &mut Groups);

	let mut Output = Vec::new();

	for Group in Groups {
		Output.push(super::Parse::Fn(
			&Lexical::Lexeme::Piece::Convert::From_Group::Fn(&Group).Pieces,
		)?);
	}

	Ok(Output)
}

use proc_macro2::{Group as Pm_Group, TokenStream as Stream};
