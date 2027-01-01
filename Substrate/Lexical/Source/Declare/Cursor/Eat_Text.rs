//! # Lexical::Declare::Cursor::Eat_Text: Eat_Text

impl<'a> super::DeclareCursor<'a> {

	/// Consume the next piece when it is a leaf with this exact text.
	pub fn Eat_Text(&mut self, Text:&str) -> bool {
		match self.Peek() {
			Some(Piece::Leaf(Leaf)) if Leaf.Text == Text => {
				self.Index += 1;

				true
			},

			_ => false,
		}
	}
}

use crate::Lexeme::Piece::LexemePiece as Piece;
