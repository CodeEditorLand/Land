//! # Lexical::Declare::Cursor::Skip: Skip

impl<'a> super::Struct<'a> {

	pub(in crate::Declare::Cursor) fn Skip(&mut self) {
		while let Some(Piece::Leaf(Leaf)) = self.Pieces.get(self.Index) {
			match Leaf.Trivia() {
				true => self.Index += 1,

				false => break,
			}
		}
	}
}

use crate::Lexeme::Piece::Enum as Piece;
