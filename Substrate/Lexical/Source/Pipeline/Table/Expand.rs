//! # Lexical::Pipeline::Table::Expand: Expand

use crate::Pipeline::Expand as Expand;
use crate::Lexeme::Piece as Piece;

impl super::Struct {
	/// Expand one call or pipe against this table.
	pub fn Expand(
		&self,

		Input:&[Piece::Enum],
	) -> Result<Vec<Piece::Enum>, String> {
		Expand::Fn::Fn(self, Input)
	}
}
