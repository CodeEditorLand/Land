//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Terminal_Layout_Info: wire method `localPty:getTerminalLayoutInfo`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getTerminalLayoutInfo`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getTerminalLayoutInfo`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:getTerminalLayoutInfo";
