//! Hosted::Test::Scan::Harness: shared serialization and cache reset for Scan tests
//!
//! ## Contract
//!
//! - `Lock`: serialize Scan tests and reset the process scan cache before
//!   each test body.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Harness/Lock.rs"]
pub mod Lock;
