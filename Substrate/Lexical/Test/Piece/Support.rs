//! # Lexical::Test::Piece::Support: shared fixtures for Piece tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Word.rs"]
pub mod Word;

#[path = "Support/Punct.rs"]
pub mod Punct;

#[path = "Support/Space.rs"]
pub mod Space;

#[path = "Support/TriviaLeafIsTrivia.rs"]
pub mod TriviaLeafIsTrivia;
