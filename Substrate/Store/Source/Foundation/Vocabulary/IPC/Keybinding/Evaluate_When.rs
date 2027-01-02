//! # Store::Foundation::Vocabulary::IPC::Keybinding::Evaluate_When: wire method `keybinding:evaluateWhen`
//!
//! ## Contract
//!
//! - `Const`: `keybinding:evaluateWhen`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `keybinding:evaluateWhen`.
///
/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
/// (`keybinding`).
pub const Const: &str = "keybinding:evaluateWhen";
