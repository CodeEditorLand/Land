//! # Store::Foundation::Vocabulary::IPC::Keybinding::Resolve: wire method `keybinding:resolve`
//!
//! ## Contract
//!
//! - `Const`: `keybinding:resolve`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `keybinding:resolve`.
///
/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
/// (`keybinding`).
pub const Const: &str = "keybinding:resolve";
