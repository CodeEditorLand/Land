//! # Lexical::Pipeline::Table::Expand: Expand

impl super::PipelineTable {
	/// Expand one call or pipe against this table.
	pub fn Expand(
		&self,

		Input:&[Piece::LexemePiece],
	) -> Result<Vec<Piece::LexemePiece>, String> {
		Expand::Fn::Fn(self, Input)
	}
}

use crate::{Lexeme::Piece, Pipeline::Expand};
