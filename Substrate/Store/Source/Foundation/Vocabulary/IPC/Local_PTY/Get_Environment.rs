//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Environment: wire method `localPty:getEnvironment`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getEnvironment`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getEnvironment`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:getEnvironment";
