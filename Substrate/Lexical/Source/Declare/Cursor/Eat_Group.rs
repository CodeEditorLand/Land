//! # Lexical::Declare::Cursor::Eat_Group: Eat_Group

impl<'a> super::DeclareCursor<'a> {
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

use crate::Lexeme::Piece::{
	LexemePiece as Piece,
	Tree::Group::TreeGroup as Group,
};
