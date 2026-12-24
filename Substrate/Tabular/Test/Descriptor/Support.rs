//! # Tabular::Test::Descriptor::Support: shared fixtures for Descriptor tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Count.rs"]
pub mod Count;

#[path = "Support/IDs.rs"]
pub mod IDs;

#[path = "Support/Rows.rs"]
pub mod Rows;

#[path = "Support/Eval.rs"]
pub mod Eval;

#[path = "Support/Consistent.rs"]
pub mod Consistent;

#[path = "Support/Fixture.rs"]
pub mod Fixture;
