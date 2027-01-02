//! # Store::Foundation::Vocabulary::Mechanism::Boundary: a service boundary surface joined from `Boundary` and `Service`
//!
//! ## Contract
//!
//! - `Const`: `boundary`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A service boundary surface joined from `Boundary` and `Service`.
///
/// Used by: Store (`Inventory::Join::Service_Boundaries`, `Mechanism`
/// rows).
pub const Const: &str = "boundary";
