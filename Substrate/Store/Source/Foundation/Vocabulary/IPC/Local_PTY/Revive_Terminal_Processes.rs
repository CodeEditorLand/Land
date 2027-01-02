//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Revive_Terminal_Processes: wire method `localPty:reviveTerminalProcesses`
//!
//! ## Contract
//!
//! - `Const`: `localPty:reviveTerminalProcesses`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:reviveTerminalProcesses`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:reviveTerminalProcesses";
