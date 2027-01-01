//! # Lexical::Lexeme::Piece::Token::Leaf::Ident: Ident

impl super::TokenLeaf {
	/// Build a synthetic identifier leaf.
	pub fn Ident(Text: &str) -> Self {
		Self {
			Joint: false,

			Kind: Kind::Ident,

			Span: Span::call_site(),

			Text: Text.to_string(),
		}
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
