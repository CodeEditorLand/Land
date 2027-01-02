//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Active: wire method `localPty:setActive`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setActive`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setActive`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:setActive";
