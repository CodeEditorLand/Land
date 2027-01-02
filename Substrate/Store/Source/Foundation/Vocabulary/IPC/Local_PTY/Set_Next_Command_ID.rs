//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Next_Command_ID: wire method `localPty:setNextCommandId`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setNextCommandId`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setNextCommandId`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:setNextCommandId";
