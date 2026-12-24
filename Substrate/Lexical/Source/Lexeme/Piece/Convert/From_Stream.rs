//! # Lexical::Lexeme::Piece::Convert::From_Stream: From_Stream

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

use crate::Lexeme::Piece::Token::Leaf::Struct as Leaf;
use crate::Lexeme::Piece::Tree::Group::Struct as Group;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Lexeme::Piece::Convert::From_Group::Fn as From_Group;

/// Convert a proc-macro token stream into Lexical pieces.
pub fn Fn(Stream:Stream) -> Vec<Piece> {
	let mut Output = Vec::new();

	for Token in Stream {
		match Token {
			Pm_Tree::Group(Group) => {
				Output.push(Piece::Group(From_Group(&Group)));
			},

			Pm_Tree::Ident(Ident) => {
				Output.push(Piece::Leaf(Leaf::Token_Ident(
					Ident.to_string(),
					Ident.span(),
				)));
			},

			Pm_Tree::Punct(Punct) => {
				Output.push(Piece::Leaf(Leaf::Token_Punct(
					Punct.as_char().to_string(),
					Punct.span(),
					Punct.spacing() == Pm_Spacing::Joint,
				)));
			},

			Pm_Tree::Literal(Literal) => {
				Output.push(Piece::Leaf(Leaf::Token_Literal(
					Literal.to_string(),
					Literal.span(),
				)));
			},
		}
	}

	Output
}
