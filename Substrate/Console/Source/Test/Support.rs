//! # Console::Test::Support: shared fixtures for Test tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Lock.rs"]
pub mod Lock;

#[path = "Support/ServeOnce.rs"]
pub mod ServeOnce;

#[path = "Support/ServeStatus.rs"]
pub mod ServeStatus;

#[path = "Support/ServeCapture.rs"]
pub mod ServeCapture;
