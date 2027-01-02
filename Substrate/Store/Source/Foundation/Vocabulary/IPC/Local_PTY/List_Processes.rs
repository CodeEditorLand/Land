//! # Store::Foundation::Vocabulary::IPC::Local_PTY::List_Processes: wire method `localPty:listProcesses`
//!
//! ## Contract
//!
//! - `Const`: `localPty:listProcesses`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:listProcesses`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:listProcesses";
