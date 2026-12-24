//! # Lexical::Lexeme::Piece::Convert::Group_Of: Group_Of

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
use crate::Lexeme::Piece::Tree::Group::Struct as Group;
use crate::Lexeme::Piece::Enum as Piece;

/// Build a group from a delimiter and pieces.
pub fn Fn(Delimiter:Delimiter, Pieces:Vec<Piece>) -> Group {
	Group { Delimiter, Pieces }
}
