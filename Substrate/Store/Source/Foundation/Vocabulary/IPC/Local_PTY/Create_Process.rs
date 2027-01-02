//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Create_Process: wire method `localPty:createProcess`
//!
//! ## Contract
//!
//! - `Const`: `localPty:createProcess`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:createProcess`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:createProcess";
