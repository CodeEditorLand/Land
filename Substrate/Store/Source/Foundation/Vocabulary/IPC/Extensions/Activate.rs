//! # Store::Foundation::Vocabulary::IPC::Extensions::Activate: wire method `extensions:activate`
//!
//! ## Contract
//!
//! - `Const`: `extensions:activate`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:activate`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:activate";
