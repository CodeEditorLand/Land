//! # Store::Foundation::Vocabulary::Status::Excluded: the mechanism is deliberately excluded from the inventory
//!
//! ## Contract
//!
//! - `Const`: `Excluded`; the status word this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The mechanism is deliberately excluded from the inventory.
///
/// Used by: Store (`Mechanism`), Maintain.
pub const Const: &str = "Excluded";
