//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Revived_PTY_New_ID: wire method `localPty:getRevivedPtyNewId`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getRevivedPtyNewId`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getRevivedPtyNewId`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:getRevivedPtyNewId";
