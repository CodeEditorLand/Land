//! # Store::Foundation::Vocabulary::IPC::Terminal::Create: wire method `terminal:create`
//!
//! ## Contract
//!
//! - `Const`: `terminal:create`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `terminal:create`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`terminal`).
pub const Const: &str = "terminal:create";
