//! # Store::Foundation::Vocabulary::IPC::Terminal::Dispose: wire method `terminal:dispose`
//!
//! ## Contract
//!
//! - `Const`: `terminal:dispose`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `terminal:dispose`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`terminal`).
pub const Const: &str = "terminal:dispose";
