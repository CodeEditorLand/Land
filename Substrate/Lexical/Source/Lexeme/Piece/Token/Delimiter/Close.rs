//! # Lexical::Lexeme::Piece::Token::Delimiter::Close: Close

impl super::TokenDelimiter {

	/// The closing spelling.
	pub fn Close(self) -> &'static str {
		match self {
			Delimiter::Parenthesis => ")",

			Delimiter::Brace => "}",

			Delimiter::Bracket => "]",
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

use crate::Lexeme::Piece::Token::Delimiter::TokenDelimiter as Delimiter;
