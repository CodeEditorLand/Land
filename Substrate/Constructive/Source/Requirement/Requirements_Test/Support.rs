//! # Constructive::Requirement::Requirements_Test::Support: shared fixtures for Requirements_Test tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/StoreLock.rs"]
pub mod StoreLock;

#[path = "Support/Files.rs"]
pub mod Files;
