//! # Lexical::Test::Block::Support: shared fixtures for Block tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Pieces.rs"]
pub mod Pieces;

#[path = "Support/GroupPieces.rs"]
pub mod GroupPieces;
