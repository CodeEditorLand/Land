//! # Store::Foundation::Vocabulary::Status::Pending: no collector reads this mechanism yet
//!
//! ## Contract
//!
//! - `Const`: `Pending`; the status word this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// No collector reads this mechanism yet.
///
/// Used by: Store (`Mechanism`), Maintain.
pub const Const: &str = "Pending";
