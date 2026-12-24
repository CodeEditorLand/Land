//! # Connective::Test::Match_Arms::Support: shared fixtures for Match_Arms tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Contract.rs"]
pub mod Contract;

#[path = "Support/Check.rs"]
pub mod Check;

#[path = "Support/Scan.rs"]
pub mod Scan;
