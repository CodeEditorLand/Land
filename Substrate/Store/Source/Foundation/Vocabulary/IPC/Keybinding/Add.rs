//! # Store::Foundation::Vocabulary::IPC::Keybinding::Add: wire method `keybinding:add`
//!
//! ## Contract
//!
//! - `Const`: `keybinding:add`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `keybinding:add`.
///
/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
/// (`keybinding`).
pub const Const: &str = "keybinding:add";
