//! # Lexical::Test::Table::Support: shared fixtures for Table tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Pieces.rs"]
pub mod Pieces;

#[path = "Support/CompileSource.rs"]
pub mod CompileSource;
