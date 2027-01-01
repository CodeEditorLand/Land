//! # Lexical::Pipeline::Table::Expand: Expand

/// Expand one call or pipe against one table.
pub fn Fn(
	Table: &super::PipelineTable,

	Input: &[Piece::LexemePiece],
) -> Result<Vec<Piece::LexemePiece>, String> {
	Expand::Fn::Fn(Table, Input)
}

use crate::{Lexeme::Piece, Pipeline::Expand};
