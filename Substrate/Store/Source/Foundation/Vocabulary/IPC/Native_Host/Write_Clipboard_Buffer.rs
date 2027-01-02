//! # Store::Foundation::Vocabulary::IPC::Native_Host::Write_Clipboard_Buffer: wire method `nativeHost:writeClipboardBuffer`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:writeClipboardBuffer`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:writeClipboardBuffer`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:writeClipboardBuffer";
