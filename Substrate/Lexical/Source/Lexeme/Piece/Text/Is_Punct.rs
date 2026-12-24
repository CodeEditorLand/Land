//! # Lexical::Lexeme::Piece::Text::Is_Punct: Is_Punct

use proc_macro2::{
	Delimiter as Pm_Delimiter,
	Group as Pm_Group,
	Literal as Pm_Literal,
	Punct as Pm_Punct,
	Spacing as Pm_Spacing,
	Span,
	TokenStream as Stream,
	TokenTree as Pm_Tree,
};

use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Token::Leaf::Struct as Leaf;
use crate::Lexeme::Piece::Enum as Piece;

/// Whether a piece is a punctuation leaf with this spelling.
pub fn Fn(Piece:&Piece, Text:&str) -> bool {
	match Piece {
		Piece::Leaf(Leaf) => Leaf.Kind != Kind::Ident && Leaf.Text == Text,

		_ => false,
	}
}
