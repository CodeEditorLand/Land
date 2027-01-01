//! # Lexical::Lexeme::Piece::Token::Kind: Kind

/// The neutral kind of one leaf token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKindEnum {

	/// An identifier or keyword.
	Ident,

	/// Punctuation.
	Punct,

	/// A literal (string, number, char, byte string, ...).
	Literal,

	/// Trivia, when a source adapter supplies it.
	Trivia,

	/// Any other leaf.
	Other,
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
