//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Uninstall_All_Auto_Replies: wire method `localPty:uninstallAllAutoReplies`
//!
//! ## Contract
//!
//! - `Const`: `localPty:uninstallAllAutoReplies`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:uninstallAllAutoReplies`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:uninstallAllAutoReplies";
