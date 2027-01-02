//! # Store::Foundation::Vocabulary::IPC::Keybinding::Lookup: wire method `keybinding:lookup`
//!
//! ## Contract
//!
//! - `Const`: `keybinding:lookup`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `keybinding:lookup`.
///
/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
/// (`keybinding`).
pub const Const: &str = "keybinding:lookup";
