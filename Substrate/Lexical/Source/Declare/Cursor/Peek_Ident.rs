//! # Lexical::Declare::Cursor::Peek_Ident: Peek_Ident

use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Enum as Piece;

impl<'a> super::Struct<'a> {
	/// The next piece when it is an identifier, with its spelling.
	pub fn Peek_Ident(&mut self) -> Option<&'a str> {
		match self.Peek()? {
			Piece::Leaf(Leaf) if Leaf.Kind == Kind::Ident => {
				Some(Leaf.Text.as_str())
			},

			_ => None,
		}
	}
}
