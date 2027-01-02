//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Install_Auto_Reply: wire method `localPty:installAutoReply`
//!
//! ## Contract
//!
//! - `Const`: `localPty:installAutoReply`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:installAutoReply`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:installAutoReply";
