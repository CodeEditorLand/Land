//! # Lexical::Block::Argument: split a parenthesised argument list
//!
//! ## Contract
//!
//! - Pieces inside one `( ... )` group MUST split on top-level commas and
//!   normalise each argument.
//! - An empty list MUST yield no arguments; nested groups MUST be preserved.
//!
//! ## Limits
//!
//! - One splitter shared by call expansion and definition parsing.
//! - No error path here; callers report refusals.

use crate::Piece::{Kind, Normalize, Piece};

/// Split a parenthesised argument list on top-level commas.
pub fn Fn(Pieces:&[Piece]) -> Vec<Vec<Piece>> {
	let mut Output = Vec::new();

	let mut Current = Vec::new();

	for Each in Pieces {
		match Each {
			Piece::Leaf(Leaf)
				if Leaf.Text == "," && Leaf.Kind != Kind::Ident =>
			{
				Output.push(Normalize(&Current));

				Current = Vec::new();
			},

			Other => Current.push(Other.clone()),
		}
	}

	let Last = Normalize(&Current);

	match Last.is_empty() && Output.is_empty() {
		true => {},

		false => Output.push(Last),
	}

	Output
}
