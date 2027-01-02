//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Input: wire method `localPty:input`
//!
//! ## Contract
//!
//! - `Const`: `localPty:input`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:input`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:input";
