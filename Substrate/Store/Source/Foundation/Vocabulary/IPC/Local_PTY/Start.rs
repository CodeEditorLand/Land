//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Start: wire method `localPty:start`
//!
//! ## Contract
//!
//! - `Const`: `localPty:start`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:start`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:start";
