//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Shell_Integration_Active: wire method `localPty:setShellIntegrationActive`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setShellIntegrationActive`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setShellIntegrationActive`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:setShellIntegrationActive";
