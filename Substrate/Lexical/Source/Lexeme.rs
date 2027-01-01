//! # Lexical::Lexeme: the owned token tree and its text helpers
//!
//! ## Contract
//!
//! - `Piece::LexemePiece` MUST mirror `proc_macro2::TokenTree`;
//!   `Piece::Convert::*::Fn` MUST round-trip a token stream and keep all three
//!   group delimiters.
//! - `Piece::Text::*::Fn` MUST trim/normalise trivia and neutralise spans.
//! - `Render::Text::Fn` MUST render every leaf and group delimiter.
//! - `Token::*::Fn` MUST split PascalCase, capitalise, compare plural-tolerant
//!   and derive the whole-name key.
//!
//! ## Limits
//!
//! - Pure token and string helpers; no matching policy or I/O.

pub mod Piece;

pub mod Render;

pub mod Token;
