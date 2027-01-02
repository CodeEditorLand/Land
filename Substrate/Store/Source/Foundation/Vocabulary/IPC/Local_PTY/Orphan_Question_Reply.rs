//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Orphan_Question_Reply: wire method `localPty:orphanQuestionReply`
//!
//! ## Contract
//!
//! - `Const`: `localPty:orphanQuestionReply`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:orphanQuestionReply`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:orphanQuestionReply";
