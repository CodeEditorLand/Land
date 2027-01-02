//! # Store::Foundation::Vocabulary::IPC::Extensions::Get_Uninstalled: wire method `extensions:getUninstalled`
//!
//! ## Contract
//!
//! - `Const`: `extensions:getUninstalled`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:getUninstalled`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:getUninstalled";
