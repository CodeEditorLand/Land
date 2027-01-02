//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Serialize_Terminal_State: wire method `localPty:serializeTerminalState`
//!
//! ## Contract
//!
//! - `Const`: `localPty:serializeTerminalState`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:serializeTerminalState`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:serializeTerminalState";
