//! # Lexical::Declare::Cursor::New: New

impl<'a> super::DeclareCursor<'a> {
	/// Start at the first piece.
	pub fn New(Pieces: &'a [Piece]) -> Self { Self { Index: 0, Pieces } }
}

use crate::Lexeme::Piece::LexemePiece as Piece;
