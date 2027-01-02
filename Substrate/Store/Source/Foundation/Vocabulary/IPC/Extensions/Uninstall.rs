//! # Store::Foundation::Vocabulary::IPC::Extensions::Uninstall: wire method `extensions:uninstall`
//!
//! ## Contract
//!
//! - `Const`: `extensions:uninstall`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:uninstall`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:uninstall";
