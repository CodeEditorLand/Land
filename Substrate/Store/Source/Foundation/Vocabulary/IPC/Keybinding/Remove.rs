//! # Store::Foundation::Vocabulary::IPC::Keybinding::Remove: wire method `keybinding:remove`
//!
//! ## Contract
//!
//! - `Const`: `keybinding:remove`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `keybinding:remove`.
///
/// Used by: Mountain (`WindServiceHandlers/Keybinding.rs`), Wind
/// (`keybinding`).
pub const Const: &str = "keybinding:remove";
