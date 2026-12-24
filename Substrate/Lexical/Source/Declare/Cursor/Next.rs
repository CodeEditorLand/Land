//! # Lexical::Declare::Cursor::Next: Next

use crate::Lexeme::Piece::Enum as Piece;

impl<'a> super::Struct<'a> {
	/// Consume and return the next non-trivia piece.
	pub fn Next(&mut self) -> Option<&'a Piece> {
		self.Skip();

		let Found = self.Pieces.get(self.Index)?;

		self.Index += 1;

		Some(Found)
	}
}
