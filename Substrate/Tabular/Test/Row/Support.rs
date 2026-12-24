//! # Tabular::Test::Row::Support: shared fixtures for Row tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Scratch.rs"]
pub mod Scratch;

#[path = "Support/Item.rs"]
pub mod Item;
