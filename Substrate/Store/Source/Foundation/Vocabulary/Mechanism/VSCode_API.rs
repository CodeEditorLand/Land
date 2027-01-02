//! # Store::Foundation::Vocabulary::Mechanism::VSCode_API: a `vscode.<namespace>.<member>` API surface
//!
//! ## Contract
//!
//! - `Const`: `vscode-api`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `vscode.<namespace>.<member>` API surface.
///
/// Used by: Store (Mechanism rows).
pub const Const: &str = "vscode-api";
