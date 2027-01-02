//! # Store::Foundation::Vocabulary::IPC::Extensions::Get_Installed: wire method `extensions:getInstalled`
//!
//! ## Contract
//!
//! - `Const`: `extensions:getInstalled`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:getInstalled`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:getInstalled";
