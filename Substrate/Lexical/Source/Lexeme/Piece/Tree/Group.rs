//! # Lexical::Lexeme::Piece::Tree::Group: Group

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

use crate::Lexeme::Piece::Token::Delimiter::Enum as Delimiter;
use crate::Lexeme::Piece::Enum as Piece;

/// A delimited group of pieces.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The delimiter pair.
	pub Delimiter:Delimiter,

	/// The pieces inside the delimiters.
	pub Pieces:Vec<Piece>,
}
