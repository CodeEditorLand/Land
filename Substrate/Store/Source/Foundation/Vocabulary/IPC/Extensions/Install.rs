//! # Store::Foundation::Vocabulary::IPC::Extensions::Install: wire method `extensions:install`
//!
//! ## Contract
//!
//! - `Const`: `extensions:install`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:install`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:install";
