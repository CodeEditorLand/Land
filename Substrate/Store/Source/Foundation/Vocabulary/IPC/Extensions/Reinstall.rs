//! # Store::Foundation::Vocabulary::IPC::Extensions::Reinstall: wire method `extensions:reinstall`
//!
//! ## Contract
//!
//! - `Const`: `extensions:reinstall`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:reinstall`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:reinstall";
