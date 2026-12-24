//! # Lexical::Declare::Cursor::Eat_Group: Eat_Group

use crate::Lexeme::Piece::Tree::Group::Struct as Group;
use crate::Lexeme::Piece::Enum as Piece;

impl<'a> super::Struct<'a> {
	/// Consume the next piece when it is a group, with its delimiter.
	pub fn Eat_Group(&mut self) -> Option<&'a Group> {
		match self.Peek()? {
			Piece::Group(Found) => {
				self.Index += 1;

				Some(Found)
			},

			_ => None,
		}
	}
}
