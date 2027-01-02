//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Default_System_Shell: wire method `localPty:getDefaultSystemShell`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getDefaultSystemShell`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getDefaultSystemShell`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:getDefaultSystemShell";
