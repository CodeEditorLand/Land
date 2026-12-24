//! # Lexical::Pipeline::Expand::Split_Pipe: Split_Pipe

use proc_macro2::Span;

use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Enum as Piece;

/// Find the first top-level `|>` or `Then`.
pub(in crate::Pipeline::Expand) fn Fn(Input:&[Piece]) -> Option<(&[Piece], &[Piece])> {
	for Index in 0..Input.len() {
		let Is_Bar = matches!(&Input[Index], Piece::Leaf(Leaf) if Leaf.Text == "|")
			&& matches!(
				Input.get(Index + 1),

				Some(Piece::Leaf(Leaf)) if Leaf.Text == ">"
			);

		let Is_Then = matches!(&Input[Index], Piece::Leaf(Leaf) if Leaf.Kind == Kind::Ident && Leaf.Text == "Then");

		if Is_Bar {
			return Some((&Input[..Index], &Input[Index + 2..]));
		}

		if Is_Then {
			return Some((&Input[..Index], &Input[Index + 1..]));
		}
	}

	None
}
