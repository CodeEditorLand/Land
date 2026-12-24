//! # Constructive::Test::CfgGate::Support: shared fixtures for CfgGate tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Source.rs"]
pub mod Source;

#[path = "Support/Walk.rs"]
pub mod Walk;
