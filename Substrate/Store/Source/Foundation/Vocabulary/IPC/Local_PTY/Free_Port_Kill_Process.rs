//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Free_Port_Kill_Process: wire method `localPty:freePortKillProcess`
//!
//! ## Contract
//!
//! - `Const`: `localPty:freePortKillProcess`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:freePortKillProcess`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:freePortKillProcess";
