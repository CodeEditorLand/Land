//! # Lexical::Test::Folder::Support: shared fixtures for Folder tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Pieces.rs"]
pub mod Pieces;

#[path = "Support/Parse.rs"]
pub mod Parse;

#[path = "Support/Word.rs"]
pub mod Word;

#[path = "Support/Punct.rs"]
pub mod Punct;

#[path = "Support/Split.rs"]
pub mod Split;
