//! # Store::Foundation::Vocabulary::IPC::Native_Host::Has_Clipboard: wire method `nativeHost:hasClipboard`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:hasClipboard`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:hasClipboard`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:hasClipboard";
