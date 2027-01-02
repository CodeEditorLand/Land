//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Request_Detach_Instance: wire method `localPty:requestDetachInstance`
//!
//! ## Contract
//!
//! - `Const`: `localPty:requestDetachInstance`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:requestDetachInstance`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:requestDetachInstance";
