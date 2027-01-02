//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Process_Binary: wire method `localPty:processBinary`
//!
//! ## Contract
//!
//! - `Const`: `localPty:processBinary`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:processBinary`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:processBinary";
