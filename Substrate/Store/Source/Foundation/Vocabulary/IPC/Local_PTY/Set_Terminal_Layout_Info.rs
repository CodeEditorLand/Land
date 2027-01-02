//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Terminal_Layout_Info: wire method `localPty:setTerminalLayoutInfo`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setTerminalLayoutInfo`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setTerminalLayoutInfo`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:setTerminalLayoutInfo";
