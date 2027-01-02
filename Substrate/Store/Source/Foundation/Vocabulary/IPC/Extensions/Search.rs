//! # Store::Foundation::Vocabulary::IPC::Extensions::Search: wire method `extensions:search`
//!
//! ## Contract
//!
//! - `Const`: `extensions:search`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:search`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:search";
