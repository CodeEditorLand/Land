//! # Lexical::Declare::Block::Body: Body

/// A template body or a pipe body.
#[derive(Debug, Clone)]
pub enum Enum {
	/// A `quote { ... }` template, outer trivia trimmed.
	Template(Vec<Piece>),

	/// A `|>` / `Then` pipe of steps.
	Pipe(Vec<Step>),
}

use crate::Declare::Block::Step::Struct as Step;
use crate::Declare::Block::Pipe::Fn as Pipe;
use crate::Lexeme::Piece::Enum as Piece;
