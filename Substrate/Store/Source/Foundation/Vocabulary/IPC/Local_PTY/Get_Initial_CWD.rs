//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Initial_CWD: wire method `localPty:getInitialCwd`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getInitialCwd`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getInitialCwd`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:getInitialCwd";
