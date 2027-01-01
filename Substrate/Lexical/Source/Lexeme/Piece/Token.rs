//! # Lexical::Lexeme::Piece::Token: leaf tokens and delimiters
//!
//! ## Contract
//!
//! - `Kind::TokenKindEnum` is the neutral leaf kind;
//!   `Delimiter::TokenDelimiter` is the delimiter pair; `Leaf::TokenLeaf` is
//!   one leaf token with kind, text, span and jointness.
//!
//! ## Limits
//!
//! - Plain values; constructors and predicates live in child modules.

pub mod Delimiter;

pub mod Kind;

pub mod Leaf;
