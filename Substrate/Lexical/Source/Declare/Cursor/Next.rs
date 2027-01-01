//! # Lexical::Declare::Cursor::Next: Next

impl<'a> super::DeclareCursor<'a> {

	/// Consume and return the next non-trivia piece.
	pub fn Next(&mut self) -> Option<&'a Piece> {
		self.Skip();

		let Found = self.Pieces.get(self.Index)?;

		self.Index += 1;

		Some(Found)
	}
}

use crate::Lexeme::Piece::LexemePiece as Piece;
