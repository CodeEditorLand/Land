//! # Lexical::Lexeme::Piece::Token::Leaf::Is_Literal: Is_Literal

impl super::TokenLeaf {

	/// Whether the leaf spells a literal.
	pub fn Is_Literal(&self) -> bool { self.Kind == Kind::Literal }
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
