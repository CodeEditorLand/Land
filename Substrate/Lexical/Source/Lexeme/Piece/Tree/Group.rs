//! # Lexical::Lexeme::Piece::Tree::Group: Group

/// A delimited group of pieces.
#[derive(Debug, Clone)]
pub struct TreeGroup {
	/// The delimiter pair.
	pub Delimiter: Delimiter,

	/// The pieces inside the delimiters.
	pub Pieces: Vec<Piece>,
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

use crate::Lexeme::Piece::{
	LexemePiece as Piece,
	Token::Delimiter::TokenDelimiter as Delimiter,
};
