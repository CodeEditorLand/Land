//! # Store::Foundation::Vocabulary::IPC::Terminal::Show: wire method `terminal:show`
//!
//! ## Contract
//!
//! - `Const`: `terminal:show`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `terminal:show`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`terminal`).
pub const Const: &str = "terminal:show";
