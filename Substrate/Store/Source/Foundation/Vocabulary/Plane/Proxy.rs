//! # Store::Foundation::Vocabulary::Plane::Proxy: a proxy interface method surface
//!
//! ## Contract
//!
//! - `Const`: `Proxy`; the plane name this leaf names. The item documentation
//!   records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A proxy interface method surface.
///
/// Used by: Store (`Inventory::Join::Proxy_Methods`, `Surface` rows).
pub const Const: &str = "Proxy";
