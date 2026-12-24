//! # Lexical::Lexeme::Piece::Text::Needs_Space: Needs_Space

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

/// Whether two adjacent pieces need a space between them.
pub(in crate::Lexeme::Piece) fn Fn(Prev:&Piece, Next:&Piece) -> bool {
	if let Piece::Leaf(Leaf) = Prev {
		if matches!(
			Leaf.Text.as_str(),
			"(" | "[" | "{" | "." | "#" | "&" | "!" | "@"
		) {
			return false;
		}
	}

	if let Piece::Leaf(Leaf) = Next {
		if matches!(
			Leaf.Text.as_str(),
			"." | "," | ";" | ":" | ")" | "]" | "}" | "?" | "!"
		) {
			return false;
		}
	}

	true
}
