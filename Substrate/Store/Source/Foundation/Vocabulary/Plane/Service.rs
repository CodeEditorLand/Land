//! # Store::Foundation::Vocabulary::Plane::Service: a service declaration
//!
//! ## Contract
//!
//! - `Const`: `Service`; the plane name this leaf names. The item documentation
//!   records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A service declaration.
///
/// Used by: Store.
pub const Const: &str = "Service";
