//! # Eliminate::Test::Integration::Support: shared fixtures for Integration tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/TransformSupport.rs"]
pub mod TransformSupport;

#[path = "Support/CompileSupport.rs"]
pub mod CompileSupport;
