//! # Lexical::Declare::Cursor::Peek_Ident: Peek_Ident

impl<'a> super::DeclareCursor<'a> {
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

use crate::Lexeme::Piece::{
	LexemePiece as Piece,
	Token::Kind::TokenKindEnum as Kind,
};
