//! # Store::Foundation::Vocabulary::Mechanism::Register_Command: a `registerCommand('id', handler)` call
//!
//! ## Contract
//!
//! - `Const`: `registerCommand`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `registerCommand('id', handler)` call.
///
/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Commands`
/// collector).
pub const Const: &str = "registerCommand";
