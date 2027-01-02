//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Acknowledge_Data_Event: wire method `localPty:acknowledgeDataEvent`
//!
//! ## Contract
//!
//! - `Const`: `localPty:acknowledgeDataEvent`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:acknowledgeDataEvent`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:acknowledgeDataEvent";
