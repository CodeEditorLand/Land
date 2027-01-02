//! # Store::Foundation::Vocabulary::IPC::Extensions::Get_Manifest: wire method `extensions:getManifest`
//!
//! ## Contract
//!
//! - `Const`: `extensions:getManifest`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:getManifest`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:getManifest";
