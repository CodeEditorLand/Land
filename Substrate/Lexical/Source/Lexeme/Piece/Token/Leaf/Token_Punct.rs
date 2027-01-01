//! # Lexical::Lexeme::Piece::Token::Leaf::Token_Punct: Token_Punct

impl super::TokenLeaf {
	/// Build a leaf from a proc-macro punctuation token.
	pub fn Token_Punct(Text: String, Span: Span, Joint: bool) -> Self {
		Self { Joint, Kind: Kind::Punct, Span, Text }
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
