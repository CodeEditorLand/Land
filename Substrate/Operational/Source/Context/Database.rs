//! # Operational::Context::Database: the store's own identity
//!
//! ## Contract
//!
//! - `Fn() -> String` MUST return the store's own identity from the current
//!   context (empty when unnamed).
//!
//! ## Limits
//!
//! - Reads the current context only.

/// The store's own identity from the current context (empty when unnamed).
pub fn Fn() -> String { super::Current::Fn().Body.Database }
