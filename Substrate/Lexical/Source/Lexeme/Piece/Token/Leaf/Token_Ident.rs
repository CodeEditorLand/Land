//! # Lexical::Lexeme::Piece::Token::Leaf::Token_Ident: Token_Ident

impl super::TokenLeaf {
	/// Build a leaf from a proc-macro identifier token.
	pub fn Token_Ident(Text: String, Span: Span) -> Self {
		Self { Joint: false, Kind: Kind::Ident, Span, Text }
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
