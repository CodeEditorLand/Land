//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Write: wire method `localPty:write`
//!
//! ## Contract
//!
//! - `Const`: `localPty:write`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:write`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:write";
