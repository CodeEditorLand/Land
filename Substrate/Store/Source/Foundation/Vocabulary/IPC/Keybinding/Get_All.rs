//! # Store::Foundation::Vocabulary::IPC::Keybinding::Get_All: wire method `keybinding:getAll`
//!
//! ## Contract
//!
//! - `Const`: `keybinding:getAll`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `keybinding:getAll`.
///
/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
/// (`keybinding`).
pub const Const: &str = "keybinding:getAll";
