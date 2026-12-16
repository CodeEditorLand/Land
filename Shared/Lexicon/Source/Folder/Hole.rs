//! # Lexicon::Folder::Hole: build a `#Name` interpolation
//!
//! ## What this is
//!
//! Builds the `#Name` token pair a template interpolates.
//!
//! ## Why it exists
//!
//! Pipe folding and shape arguments need the same hole spelling; one builder
//! keeps punctuation and span identical.
//!
//! ## What it refuses
//!
//! Nothing: a hole is syntax, not a judgment.

use crate::Piece::{Leaf, Piece};

/// Build the `#Name` hole pieces a template interpolates.
pub fn Fn(Name:&str) -> Vec<Piece> {

	vec![Piece::Leaf(Leaf::Punct("#")), Piece::Leaf(Leaf::Ident(Name))]
}
