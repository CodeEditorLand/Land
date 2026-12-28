//! # Lexical::Declare::Cursor::New: New

impl<'a> super::Struct<'a> {

	/// Start at the first piece.
	pub fn New(Pieces:&'a [Piece]) -> Self { Self { Index:0, Pieces } }
}

use crate::Lexeme::Piece::Enum as Piece;
