//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Shell_Execution_Start: wire method `localPty:shellExecutionStart`
//!
//! ## Contract
//!
//! - `Const`: `localPty:shellExecutionStart`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:shellExecutionStart`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:shellExecutionStart";
