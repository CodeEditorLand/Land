//! # Eliminate::Test::Syntactic::Support: shared fixtures for Syntactic tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Transform.rs"]
pub mod Transform;

#[path = "Support/TransformWith.rs"]
pub mod TransformWith;

#[path = "Support/Norm.rs"]
pub mod Norm;

#[path = "Support/AssertEliminates.rs"]
pub mod AssertEliminates;

#[path = "Support/AssertUnchanged.rs"]
pub mod AssertUnchanged;
