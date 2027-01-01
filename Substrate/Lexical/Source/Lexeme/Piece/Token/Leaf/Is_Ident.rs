//! # Lexical::Lexeme::Piece::Token::Leaf::Is_Ident: Is_Ident

impl super::TokenLeaf {

	/// Whether the leaf spells an identifier or keyword.
	pub fn Is_Ident(&self) -> bool {
		self.Kind == Kind::Ident || self.Text == "_"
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
