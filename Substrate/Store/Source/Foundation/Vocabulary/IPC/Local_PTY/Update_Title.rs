//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Update_Title: wire method `localPty:updateTitle`
//!
//! ## Contract
//!
//! - `Const`: `localPty:updateTitle`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:updateTitle`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:updateTitle";
