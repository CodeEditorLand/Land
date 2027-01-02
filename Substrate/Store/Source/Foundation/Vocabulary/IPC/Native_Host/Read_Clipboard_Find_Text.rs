//! # Store::Foundation::Vocabulary::IPC::Native_Host::Read_Clipboard_Find_Text: wire method `nativeHost:readClipboardFindText`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:readClipboardFindText`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:readClipboardFindText`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:readClipboardFindText";
