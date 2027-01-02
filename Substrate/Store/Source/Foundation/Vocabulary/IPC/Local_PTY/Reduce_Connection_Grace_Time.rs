//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Reduce_Connection_Grace_Time: wire method `localPty:reduceConnectionGraceTime`
//!
//! ## Contract
//!
//! - `Const`: `localPty:reduceConnectionGraceTime`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:reduceConnectionGraceTime`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:reduceConnectionGraceTime";
