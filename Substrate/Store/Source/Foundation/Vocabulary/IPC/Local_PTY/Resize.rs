//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Resize: wire method `localPty:resize`
//!
//! ## Contract
//!
//! - `Const`: `localPty:resize`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:resize`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:resize";
