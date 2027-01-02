//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Dispose: wire method `localPty:dispose`
//!
//! ## Contract
//!
//! - `Const`: `localPty:dispose`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:dispose`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:dispose";
