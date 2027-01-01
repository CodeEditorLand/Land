//! # Lexical::Lexeme::Piece::Convert::Group_Of: Group_Of

/// Build a group from a delimiter and pieces.
pub fn Fn(Delimiter: Delimiter, Pieces: Vec<Piece>) -> Group {
	Group { Delimiter, Pieces }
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
	Tree::Group::TreeGroup as Group,
};
