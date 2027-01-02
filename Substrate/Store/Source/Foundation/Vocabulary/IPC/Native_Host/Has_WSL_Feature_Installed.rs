//! # Store::Foundation::Vocabulary::IPC::Native_Host::Has_WSL_Feature_Installed: wire method `nativeHost:hasWSLFeatureInstalled`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:hasWSLFeatureInstalled`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:hasWSLFeatureInstalled`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:hasWSLFeatureInstalled";
