//! # Store::Foundation::Vocabulary::IPC::Native_Host::Read_Clipboard_Buffer: wire method `nativeHost:readClipboardBuffer`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:readClipboardBuffer`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:readClipboardBuffer`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:readClipboardBuffer";
