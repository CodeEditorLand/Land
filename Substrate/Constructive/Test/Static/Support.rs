//! # Constructive::Test::Static::Support: shared fixtures for Static tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Capabilities.rs"]
pub mod Capabilities;

#[path = "Support/Compositions.rs"]
pub mod Compositions;

#[path = "Support/Routes.rs"]
pub mod Routes;

#[path = "Support/Subscriptions.rs"]
pub mod Subscriptions;
