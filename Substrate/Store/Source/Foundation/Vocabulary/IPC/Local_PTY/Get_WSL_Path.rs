//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_WSL_Path: wire method `localPty:getWslPath`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getWslPath`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getWslPath`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Native/Terminal/TerminalRouter.rs`), Wind
/// (`localPty`).
pub const Const: &str = "localPty:getWslPath";
