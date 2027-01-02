//! # Store::Foundation::Vocabulary::Mechanism::Register_Keybinding_Rule: a `registerKeybindingRule({ id, key })` call
//!
//! ## Contract
//!
//! - `Const`: `registerKeybindingRule`; the mechanism id this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `registerKeybindingRule({ id, key })` call.
///
/// Used by: Store (Mechanism rows), Rest (`Fact::Scan::Collect`
/// keybinding rows).
pub const Const: &str = "registerKeybindingRule";
