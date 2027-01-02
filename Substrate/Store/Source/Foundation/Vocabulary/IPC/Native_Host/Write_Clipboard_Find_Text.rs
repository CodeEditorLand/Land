//! # Store::Foundation::Vocabulary::IPC::Native_Host::Write_Clipboard_Find_Text: wire method `nativeHost:writeClipboardFindText`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:writeClipboardFindText`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:writeClipboardFindText`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:writeClipboardFindText";
