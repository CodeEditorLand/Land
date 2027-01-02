//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Detach_From_Process: wire method `localPty:detachFromProcess`
//!
//! ## Contract
//!
//! - `Const`: `localPty:detachFromProcess`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:detachFromProcess`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:detachFromProcess";
