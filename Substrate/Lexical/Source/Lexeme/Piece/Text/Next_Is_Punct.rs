//! # Lexical::Lexeme::Piece::Text::Next_Is_Punct: Next_Is_Punct

/// Whether the next non-trivia piece is punctuation.
pub(in crate::Lexeme::Piece) fn Fn(Pieces:&[Piece], Start:usize) -> bool {
	let mut Index = Start;

	while Index < Pieces.len() {
		match &Pieces[Index] {
			Piece::Leaf(Leaf) if Leaf.Trivia() => {
				Index += 1;
			},

			Piece::Leaf(Leaf) => {
				return !Leaf.Is_Ident() && !Leaf.Is_Literal();
			},

			Piece::Group(_) => return false,
		}
	}

	false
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

use crate::Lexeme::Piece::Token::Leaf::Struct as Leaf;
use crate::Lexeme::Piece::Enum as Piece;
