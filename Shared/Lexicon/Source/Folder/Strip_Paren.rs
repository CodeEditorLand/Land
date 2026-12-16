//! # Lexicon::Folder::Strip_Paren: drop one redundant outer paren pair
//!
//! ## What this is
//!
//! Returns the trimmed input, unwrapping one outer `( ... )` group.
//!
//! ## Why it exists
//!
//! Pipe folding accumulates parenthesised inputs; stripping one pair keeps the
//! emitted expression from growing redundant parentheses.
//!
//! ## What it refuses
//!
//! Nothing: an input without one outer parenthesised group is returned trimmed.

use crate::Piece::{Delimiter, Piece, Trim};

/// Drop one redundant outer parenthesis pair around an accumulated input.
pub fn Fn(Input:&[Piece]) -> Vec<Piece> {

	let Trimmed = Trim(Input);

	if Trimmed.len() == 1 {
		if let Piece::Group(Group) = &Trimmed[0] {
			if Group.Delimiter == Delimiter::Parenthesis {
				return Group.Pieces.clone();
			}
		}
	}

	Trimmed
}
