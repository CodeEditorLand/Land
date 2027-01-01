//! # Factory::Expand::Bind::Expand: expand one lexeme call
//!
//! ## Contract
//!
//! - `Fn(<Table>, <Pieces>, <Provider>) -> Result<Vec<Piece>, String>`: expands
//!   one lexeme call, resolving a whole-call `Bind("key")` through the provider
//!   first.
//!
//! ## Limits
//!
//! - Falls back to `Lexical::Pipeline::Table::Expand::Fn` when the call is not
//!   `Bind`.

/// Expand one lexeme call, resolving a whole-call `Bind("key")` through the
/// provider first.
pub(crate) fn Fn(
	Table: &Table,

	Pieces: &[Piece],

	Provider: &dyn Provider::ProviderProvider,
) -> Result<Vec<Piece>, String> {
	if let Some(Key) = super::Key::Fn(Pieces)? {
		return match Provider.Resolve(&Key)? {
			Some(Value) => Ok(Value),

			None => Err(format!("no provider value for `Bind(\"{Key}\")`")),
		};
	}

	Expand_Table(Table, Pieces)
}

use Lexical::{
	Lexeme::Piece::LexemePiece as Piece,
	Pipeline::Table::{Expand::Fn as Expand_Table, PipelineTable as Table},
};

use crate::Provider::Provider;
