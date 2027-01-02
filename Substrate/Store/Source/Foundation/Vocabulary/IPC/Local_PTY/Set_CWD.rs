//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_CWD: wire method `localPty:setCwd`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setCwd`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setCwd`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:setCwd";
