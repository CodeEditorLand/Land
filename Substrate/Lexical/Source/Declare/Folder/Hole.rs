//! # Lexical::Declare::Folder::Hole: build a `#Name` interpolation
//!
//! ## Contract
//!
//! - `Fn` MUST build the `#Name` token pair with identical punctuation and span
//!   for pipe folding and shape arguments.
//!
//! ## Limits
//!
//! - A hole is syntax, not a judgment.
//! - One builder; no second hole spelling.

use crate::Lexeme::Piece::Token::Leaf::Struct as Leaf;
use crate::Lexeme::Piece::Enum as Piece;

/// Build the `#Name` hole pieces a template interpolates.
pub fn Fn(Name:&str) -> Vec<Piece> {
	vec![Piece::Leaf(Leaf::Punct("#")), Piece::Leaf(Leaf::Ident(Name))]
}
