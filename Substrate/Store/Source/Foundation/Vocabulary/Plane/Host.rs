//! # Store::Foundation::Vocabulary::Plane::Host: a host port
//!
//! ## Contract
//!
//! - `Const`: `Host`; the plane name this leaf names. The item documentation
//!   records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A host port.
///
/// Used by: Store.
pub const Const: &str = "Host";
