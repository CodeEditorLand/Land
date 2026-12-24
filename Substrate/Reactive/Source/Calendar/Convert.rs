//! # Reactive::Schedule::Calendar::Convert: ISO-8601 and Unix-second conversion
//!
//! ## Contract
//!
//! - `Epoch::Fn` converts an ISO-8601 instant to seconds since the Unix epoch.
//! - `Stamp::Fn` converts seconds since the Unix epoch to an ISO-8601 UTC
//!   instant.
//!
//! ## Limits
//!
//! - Pure conversion; no external time crate.

#[path = "Convert/Epoch.rs"]
pub mod Epoch;

#[path = "Convert/Stamp.rs"]
pub mod Stamp;
