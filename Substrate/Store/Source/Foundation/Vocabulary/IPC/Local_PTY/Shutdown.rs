//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Shutdown: wire method `localPty:shutdown`
//!
//! ## Contract
//!
//! - `Const`: `localPty:shutdown`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:shutdown`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:shutdown";
