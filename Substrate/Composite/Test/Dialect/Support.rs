//! # Composite::Test::Dialect::Support: shared fixtures for Dialect tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Sample.rs"]
pub mod Sample;

#[path = "Support/Expected.rs"]
pub mod Expected;
