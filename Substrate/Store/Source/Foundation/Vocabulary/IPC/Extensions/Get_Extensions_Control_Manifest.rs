//! # Store::Foundation::Vocabulary::IPC::Extensions::Get_Extensions_Control_Manifest: wire method `extensions:getExtensionsControlManifest`
//!
//! ## Contract
//!
//! - `Const`: `extensions:getExtensionsControlManifest`; the IPC wire method
//!   this leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:getExtensionsControlManifest`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:getExtensionsControlManifest";
