//! # Lexical::Pipeline::Table::Expand: Expand

impl super::Struct {

	/// Expand one call or pipe against this table.
	pub fn Expand(
		&self,

		Input:&[Piece::Enum],
	) -> Result<Vec<Piece::Enum>, String> {
		Expand::Fn::Fn(self, Input)
	}
}

use crate::{Lexeme::Piece, Pipeline::Expand};
