//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Accept_Detach_Instance_Reply: wire method `localPty:acceptDetachInstanceReply`
//!
//! ## Contract
//!
//! - `Const`: `localPty:acceptDetachInstanceReply`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:acceptDetachInstanceReply`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:acceptDetachInstanceReply";
