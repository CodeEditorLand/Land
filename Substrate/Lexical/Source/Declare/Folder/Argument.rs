//! # Lexical::Declare::Folder::Argument: pass a pipe argument into a step
//!
//! ## Contract
//!
//! - An argument naming an enclosing shape parameter MUST become a `#Param`
//!   hole; any other expression MUST pass through trimmed.
//! - A non-parameter expression MUST be passed through unchanged.
//!
//! ## Limits
//!
//! - A pipe is point-free; parameters are holes, constants/closures pass as
//!   written.
//! - Decided at fold time.

use crate::Declare::Block::Declaration::Struct as Declaration;
use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Text::Normalize::Fn as Normalize;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Declare::Folder::Hole as Hole;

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
