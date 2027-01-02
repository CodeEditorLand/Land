//! # Store::Foundation::Vocabulary::IPC::Extensions::Is_Active: wire method `extensions:isActive`
//!
//! ## Contract
//!
//! - `Const`: `extensions:isActive`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:isActive`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:isActive";
