//! # Store::Foundation::Vocabulary::IPC::Extensions::Get_All: wire method `extensions:getAll`
//!
//! ## Contract
//!
//! - `Const`: `extensions:getAll`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:getAll`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:getAll";
