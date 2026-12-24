//! # Projective::Test::Render::Support: shared fixtures for Render tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/BodyOf.rs"]
pub mod BodyOf;

#[path = "Support/ZeroCount.rs"]
pub mod ZeroCount;

#[path = "Support/NoIds.rs"]
pub mod NoIds;

#[path = "Support/NoRows.rs"]
pub mod NoRows;

#[path = "Support/NoEval.rs"]
pub mod NoEval;

#[path = "Support/NoConsistent.rs"]
pub mod NoConsistent;
