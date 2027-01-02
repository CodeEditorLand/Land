//! # Store::Foundation::Vocabulary::Collector::Pending: no collector reads this mechanism yet
//!
//! ## Contract
//!
//! - `Const`: `Pending`; the collector name this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// No collector reads this mechanism yet.
///
/// Used by: Store (`Mechanism`).
pub const Const: &str = "Pending";
