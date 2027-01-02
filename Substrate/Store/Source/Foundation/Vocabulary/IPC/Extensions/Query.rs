//! # Store::Foundation::Vocabulary::IPC::Extensions::Query: wire method `extensions:query`
//!
//! ## Contract
//!
//! - `Const`: `extensions:query`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:query`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:query";
