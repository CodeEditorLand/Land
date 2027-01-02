//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Send_Signal: wire method `localPty:sendSignal`
//!
//! ## Contract
//!
//! - `Const`: `localPty:sendSignal`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:sendSignal`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:sendSignal";
