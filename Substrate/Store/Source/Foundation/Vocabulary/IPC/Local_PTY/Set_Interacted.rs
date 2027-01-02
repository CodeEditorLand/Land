//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Interacted: wire method `localPty:setInteracted`
//!
//! ## Contract
//!
//! - `Const`: `localPty:setInteracted`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:setInteracted`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:setInteracted";
