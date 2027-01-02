//! # Store::Foundation::Vocabulary::IPC::Extensions::Get: wire method `extensions:get`
//!
//! ## Contract
//!
//! - `Const`: `extensions:get`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:get`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:get";
