//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Profiles: wire method `localPty:getProfiles`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getProfiles`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getProfiles`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:getProfiles";
