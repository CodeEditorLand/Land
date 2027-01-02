//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Clear_Buffer: wire method `localPty:clearBuffer`
//!
//! ## Contract
//!
//! - `Const`: `localPty:clearBuffer`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:clearBuffer`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:clearBuffer";
