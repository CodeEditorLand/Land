//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Shutdown_All: wire method `localPty:shutdownAll`
//!
//! ## Contract
//!
//! - `Const`: `localPty:shutdownAll`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:shutdownAll`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:shutdownAll";
