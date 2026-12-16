//! # Lexicon::Folder::Argument: pass a pipe argument into a step
//!
//! ## What this is
//!
//! If an argument names a parameter of the enclosing shape it becomes a
//! `#Param` hole; any other expression passes through trimmed.
//!
//! ## Why it exists
//!
//! A pipe is point-free: shape parameters are holes while constants and
//! closures pass as written. One pass decides that at fold time.
//!
//! ## What it refuses
//!
//! Nothing: a non-parameter expression is passed through unchanged.

use crate::Block::Declaration;

use crate::Folder::Hole;

use crate::Piece::{Kind, Leaf, Normalize, Piece};

/// Pass a pipe argument into a step.
pub fn Fn(Value:&[Piece], Shape:&Declaration) -> Vec<Piece> {

	let Trimmed = Normalize(Value);

	let Significant:Vec<&Piece> = Trimmed
		.iter()
		.filter(|Each| !matches!(Each, Piece::Leaf(Leaf) if Leaf.Trivia()))
		.collect();

	if Significant.len() == 1 {
		if let Piece::Leaf(Leaf) = Significant[0] {
			if Leaf.Kind == Kind::Ident
				&& Shape.Parameter.iter().any(|Each| Each == &Leaf.Text)

			{
				return Hole::Fn(&Leaf.Text);
			}
		}
	}

	Trimmed
}
