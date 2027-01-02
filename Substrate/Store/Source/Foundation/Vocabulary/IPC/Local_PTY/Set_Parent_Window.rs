//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Parent_Window: wire method `localPty:setParentWindow`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setParentWindow`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setParentWindow`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:setParentWindow";
