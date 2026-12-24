//! # Lexical::Declare::Cursor::Eat_Text: Eat_Text

use crate::Lexeme::Piece::Enum as Piece;

impl<'a> super::Struct<'a> {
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
