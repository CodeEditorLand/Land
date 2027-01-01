//! # Lexical::Declare::Cursor: walk a piece list skipping trivia
//!
//! ## Contract
//!
//! - A forward cursor MUST skip whitespace/comment leaves on every look and
//!   step and provide lookahead (`Peek_N`, identifier and group checks).
//! - Every refusal MUST be reported by the calling parser.
//!
//! ## Limits
//!
//! - One skipping rule for the declaration grammar.
//! - Parser error messages name the expected token.

pub mod Done;

pub mod Eat_Group;

pub mod Eat_Ident;

pub mod Eat_Text;

pub mod New;

pub mod Next;

pub mod Peek;

pub mod Peek_Ident;

pub mod Peek_N;

pub mod Peek_Text;

pub mod Skip;

/// A forward cursor over a piece slice.
pub struct DeclareCursor<'a> {
	/// The pieces being walked.
	pub Pieces: &'a [Piece],

	/// The index of the next piece (may point at trivia).
	pub Index: usize,
}

use crate::Lexeme::Piece::LexemePiece as Piece;
