//! # Store::Foundation::Vocabulary::IPC::Output::Append_Line: wire method `output:appendLine`
//!
//! ## Contract
//!
//! - `Const`: `output:appendLine`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `output:appendLine`.
///
/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
/// (`output`).
pub const Const: &str = "output:appendLine";
