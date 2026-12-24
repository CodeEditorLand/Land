//! # Eliminate::Test::Syntactic::Support: shared fixtures for Syntactic tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or implementation used by the tests in this target.

pub mod Transform;
pub mod TransformWith;
pub mod Norm;
pub mod AssertEliminates;
pub mod AssertUnchanged;
