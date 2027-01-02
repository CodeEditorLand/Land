//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_CWD: wire method `localPty:getCwd`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getCwd`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getCwd`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:getCwd";
