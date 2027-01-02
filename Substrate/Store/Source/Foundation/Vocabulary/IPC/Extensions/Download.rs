//! # Store::Foundation::Vocabulary::IPC::Extensions::Download: wire method `extensions:download`
//!
//! ## Contract
//!
//! - `Const`: `extensions:download`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:download`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:download";
