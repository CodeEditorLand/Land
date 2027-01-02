//! # Store::Foundation::Vocabulary::Plane::Route: a route surface
//!
//! ## Contract
//!
//! - `Const`: `Route`; the plane name this leaf names. The item documentation
//!   records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A route surface.
///
/// Used by: Store (`Inventory::Join::Command_Routes`, `Surface` rows).
pub const Const: &str = "Route";
