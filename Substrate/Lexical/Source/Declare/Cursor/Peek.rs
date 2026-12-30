//! # Lexical::Declare::Cursor::Peek: Peek

impl<'a> super::Struct<'a> {

	/// The next non-trivia piece.
	pub fn Peek(&mut self) -> Option<&'a Piece> {
		self.Skip();

		self.Pieces.get(self.Index)
	}
}

use crate::Lexeme::Piece::Enum as Piece;
