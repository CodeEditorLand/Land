//! # Store::Foundation::Vocabulary::Mechanism::Contributes: an extension manifest `contributes.*` contribution
//!
//! ## Contract
//!
//! - `Const`: `contributes`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// An extension manifest `contributes.*` contribution.
///
/// Used by: Store (Mechanism rows).
pub const Const: &str = "contributes";
