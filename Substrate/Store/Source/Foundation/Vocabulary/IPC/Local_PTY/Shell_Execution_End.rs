//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Shell_Execution_End: wire method `localPty:shellExecutionEnd`
//!
//! ## Contract
//!
//! - `Const`: `localPty:shellExecutionEnd`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:shellExecutionEnd`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:shellExecutionEnd";
