//! # Lexical::Lexeme::Piece::Token::Delimiter: Delimiter

pub mod Close;

pub mod Open;

/// One delimiter pair around a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenDelimiter {

	/// `( ... )`.
	Parenthesis,

	/// `{ ... }`.
	Brace,

	/// `[ ... ]`.
	Bracket,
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
