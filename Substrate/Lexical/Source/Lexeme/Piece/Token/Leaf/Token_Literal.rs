//! # Lexical::Lexeme::Piece::Token::Leaf::Token_Literal: Token_Literal

impl super::TokenLeaf {
	/// Build a leaf from a proc-macro literal token.
	pub fn Token_Literal(Text: String, Span: Span) -> Self {
		Self { Joint: false, Kind: Kind::Literal, Span, Text }
	}
}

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

use crate::Lexeme::Piece::Token::Kind::TokenKindEnum as Kind;
