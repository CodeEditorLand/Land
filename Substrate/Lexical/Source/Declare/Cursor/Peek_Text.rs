//! # Lexical::Declare::Cursor::Peek_Text: Peek_Text

impl<'a> super::DeclareCursor<'a> {
	/// Whether the next piece is a leaf with this exact text.
	pub fn Peek_Text(&mut self, Text: &str) -> bool {
		match self.Peek() {
			Some(Piece::Leaf(Leaf)) if Leaf.Text == Text => true,

			_ => false,
		}
	}
}

use crate::Lexeme::Piece::LexemePiece as Piece;
