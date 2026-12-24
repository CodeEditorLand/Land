//! # Eliminate::Transform::Test::Support: shared fixtures for Test tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Transform.rs"]
pub mod Transform;

#[path = "Support/Normalise.rs"]
pub mod Normalise;

#[path = "Support/AssertEliminates.rs"]
pub mod AssertEliminates;

#[path = "Support/AssertUnchanged.rs"]
pub mod AssertUnchanged;
