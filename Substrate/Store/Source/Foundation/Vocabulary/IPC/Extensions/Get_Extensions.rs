//! # Store::Foundation::Vocabulary::IPC::Extensions::Get_Extensions: wire method `extensions:getExtensions`
//!
//! ## Contract
//!
//! - `Const`: `extensions:getExtensions`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:getExtensions`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:getExtensions";
