//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Refresh_Property: wire method `localPty:refreshProperty`
//!
//! ## Contract
//!
//! - `Const`: `localPty:refreshProperty`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:refreshProperty`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:refreshProperty";
