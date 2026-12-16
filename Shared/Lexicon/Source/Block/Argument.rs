//! # Lexicon::Block::Argument: split a parenthesised argument list
//!
//! ## What this is
//!
//! Splits the pieces inside one `( ... )` group on top-level commas and
//! normalises each argument.
//!
//! ## Why it exists
//!
//! Call expansion and definition parsing share one argument-list splitter, so
//! both read `Name(Arg, ...)` the same way.
//!
//! ## What it refuses
//!
//! Nothing: an empty list yields no arguments; nested groups are preserved.

use crate::Piece::{Kind, Leaf, Normalize, Piece};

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
