//! # Lexical::Declare::Block::Step: Step

/// One step of a pipe: a name and its raw argument pieces.
#[derive(Debug, Clone)]
pub struct BlockStepRow {
	/// The atom or shape name.
	pub Name: String,

	/// Each argument's pieces, outer trivia trimmed.
	pub Argument: Vec<Vec<Piece>>,
}

use crate::Lexeme::Piece::LexemePiece as Piece;
