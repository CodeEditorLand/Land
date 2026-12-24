//! # Lexical::Lexeme::Piece::Text: trim, normalise and inspect pieces
//!
//! ## Contract
//!
//! - `Trim::Fn` MUST drop outer trivia; `Normalize::Fn` MUST collapse internal
//!   whitespace only where two adjacent pieces need a space.
//! - `Is_Punct::Fn`, `Neutralize::Fn`, `Next_Is_Punct::Fn` and
//!   `Needs_Space::Fn` MUST agree on kinds and text.
//!
//! ## Limits
//!
//! - Pure piece helpers; no parser or I/O.

pub mod Is_Punct;

pub mod Needs_Space;

pub mod Neutralize;

pub mod Next_Is_Punct;

pub mod Normalize;

pub mod Trim;
