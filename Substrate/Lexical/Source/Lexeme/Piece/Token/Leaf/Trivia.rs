//! # Lexical::Lexeme::Piece::Token::Leaf::Trivia: Trivia

impl super::TokenLeaf {

	/// Whether the leaf is whitespace or a comment.
	pub fn Trivia(&self) -> bool { self.Kind == Kind::Trivia }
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
