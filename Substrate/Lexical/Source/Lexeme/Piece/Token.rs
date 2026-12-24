//! # Lexical::Lexeme::Piece::Token: leaf tokens and delimiters
//!
//! ## Contract
//!
//! - `Kind::Enum` is the neutral leaf kind; `Delimiter::Enum` is the delimiter
//!   pair; `Leaf::Struct` is one leaf token with kind, text, span and
//!   jointness.
//!
//! ## Limits
//!
//! - Plain values; constructors and predicates live in child modules.

pub mod Delimiter;

pub mod Kind;

pub mod Leaf;
