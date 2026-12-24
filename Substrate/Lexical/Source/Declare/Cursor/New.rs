//! # Lexical::Declare::Cursor::New: New

use crate::Lexeme::Piece::Enum as Piece;

impl super::Struct {
	/// Start at the first piece.
	pub fn New(Pieces:&'a [Piece]) -> Self { Self { Index:0, Pieces } }
}
