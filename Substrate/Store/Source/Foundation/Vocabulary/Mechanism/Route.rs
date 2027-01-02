//! # Store::Foundation::Vocabulary::Mechanism::Route: a route surface joined from `Route` and `Command`
//!
//! ## Contract
//!
//! - `Const`: `route`; the mechanism id this leaf names. The item documentation
//!   records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A route surface joined from `Route` and `Command`.
///
/// Used by: Store (`Inventory::Join::Command_Routes`, `Mechanism` rows).
pub const Const: &str = "route";
