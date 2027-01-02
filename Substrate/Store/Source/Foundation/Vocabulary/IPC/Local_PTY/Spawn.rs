//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Spawn: wire method `localPty:spawn`
//!
//! ## Contract
//!
//! - `Const`: `localPty:spawn`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:spawn`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:spawn";
