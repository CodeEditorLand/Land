//! # Lexical::Lexeme::Piece::Convert: convert between token streams and pieces
//!
//! ## Contract
//!
//! - `From_Group::Fn`, `Group_Of::Fn`, `From_Stream::Fn` and `To_Stream::Fn`
//!   MUST convert proc-macro token trees to pieces and back without losing
//!   delimiters or jointness.
//!
//! ## Limits
//!
//! - No parser or syntax tree; only token-tree conversion.

pub mod From_Group;

pub mod From_Stream;

pub mod Group_Of;

pub mod To_Stream;
