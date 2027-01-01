//! # Lexical::Declare::Block::Body: Body

/// A template body or a pipe body.
#[derive(Debug, Clone)]
pub enum BlockBodyEnumType {

	/// A `quote { ... }` template, outer trivia trimmed.
	Template(Vec<Piece>),

	/// A `|>` / `Then` pipe of steps.
	Pipe(Vec<Step>),
}

use crate::{
	Declare::Block::{Pipe::Fn as Pipe, Step::BlockStepRow as Step},
	Lexeme::Piece::LexemePiece as Piece,
};
