//! # Store::Foundation::Vocabulary::Mechanism::Proxy_Method: a proxy interface method joined from `Proxy` and `Schema`
//!
//! ## Contract
//!
//! - `Const`: `proxy-method`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A proxy interface method joined from `Proxy` and `Schema`.
///
/// Used by: Store (`Inventory::Join::Proxy_Methods`, `Mechanism` rows).
pub const Const: &str = "proxy-method";
