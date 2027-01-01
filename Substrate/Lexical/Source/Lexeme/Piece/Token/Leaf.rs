//! # Lexical::Lexeme::Piece::Token::Leaf: Leaf

pub mod Ident;

pub mod Is_Ident;

pub mod Is_Literal;

pub mod Punct;

pub mod Token_Ident;

pub mod Token_Literal;

pub mod Token_Punct;

pub mod Trivia;

/// One leaf token with its kind, exact text, span and jointness.
#[derive(Debug, Clone)]
pub struct TokenLeaf {
	/// The neutral token kind.
	pub Kind: Kind,

	/// The exact source spelling.
	pub Text: String,

	/// The span the token came from (call site for template tokens).
	pub Span: Span,

	/// Whether a punctuation leaf is joint with the next token.
	pub Joint: bool,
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
