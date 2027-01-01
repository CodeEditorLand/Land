//! # Lexical::Lexeme::Piece::Text::Trim: Trim

/// Drop leading and trailing trivia from a piece slice.
pub fn Fn(Pieces:&[Piece]) -> Vec<Piece> {

	let mut Start = 0usize;

	let mut End = Pieces.len();

	while Start < End {
		match &Pieces[Start] {
			Piece::Leaf(Each) if Each.Trivia() => Start += 1,

			_ => break,
		}
	}

	while End > Start {
		match &Pieces[End - 1] {
			Piece::Leaf(Each) if Each.Trivia() => End -= 1,

			_ => break,
		}
	}

	Pieces[Start..End].to_vec()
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

use crate::Lexeme::Piece::LexemePiece as Piece;
