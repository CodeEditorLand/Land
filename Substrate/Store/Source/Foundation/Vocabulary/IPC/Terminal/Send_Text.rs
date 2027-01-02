//! # Store::Foundation::Vocabulary::IPC::Terminal::Send_Text: wire method `terminal:sendText`
//!
//! ## Contract
//!
//! - `Const`: `terminal:sendText`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `terminal:sendText`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`terminal`).
pub const Const: &str = "terminal:sendText";
