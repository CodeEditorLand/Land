//! # Store::Foundation::Vocabulary::Plane::Boundary: a service boundary surface
//!
//! ## Contract
//!
//! - `Const`: `Boundary`; the plane name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A service boundary surface.
///
/// Used by: Store (`Inventory::Join::Service_Boundaries`, `Surface` rows).
pub const Const: &str = "Boundary";
