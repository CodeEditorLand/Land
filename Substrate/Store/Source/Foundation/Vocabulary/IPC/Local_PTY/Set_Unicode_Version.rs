//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Unicode_Version: wire method `localPty:setUnicodeVersion`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setUnicodeVersion`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setUnicodeVersion`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:setUnicodeVersion";
