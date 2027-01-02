//! # Store::Foundation::Vocabulary::IPC::Terminal::Hide: wire method `terminal:hide`
//!
//! ## Contract
//!
//! - `Const`: `terminal:hide`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `terminal:hide`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`terminal`).
pub const Const: &str = "terminal:hide";
