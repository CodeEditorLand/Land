//! # Store::Foundation::Vocabulary::Mechanism::Register_Extension_Point: a `registerExtensionPoint({ extensionPoint })` call
//!
//! ## Contract
//!
//! - `Const`: `registerExtensionPoint`; the mechanism id this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `registerExtensionPoint({ extensionPoint })` call.
///
/// Used by: Store (Mechanism rows), Rest (`Fact::Scan::Collect`
/// extension-point rows).
pub const Const: &str = "registerExtensionPoint";
