//! # Lexical::Declare::Cursor::Peek: Peek

impl<'a> super::DeclareCursor<'a> {

	/// The next non-trivia piece.
	pub fn Peek(&mut self) -> Option<&'a Piece> {
		self.Skip();

		self.Pieces.get(self.Index)
	}
}

use crate::Lexeme::Piece::LexemePiece as Piece;
