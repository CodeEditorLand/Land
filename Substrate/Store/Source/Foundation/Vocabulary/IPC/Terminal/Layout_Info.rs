//! # Store::Foundation::Vocabulary::IPC::Terminal::Layout_Info: wire method `terminal:layoutInfo`
//!
//! ## Contract
//!
//! - `Const`: `terminal:layoutInfo`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `terminal:layoutInfo`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`terminal`).
pub const Const: &str = "terminal:layoutInfo";
