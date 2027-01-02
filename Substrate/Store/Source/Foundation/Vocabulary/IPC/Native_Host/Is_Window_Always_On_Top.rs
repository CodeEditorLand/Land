//! # Store::Foundation::Vocabulary::IPC::Native_Host::Is_Window_Always_On_Top: wire method `nativeHost:isWindowAlwaysOnTop`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:isWindowAlwaysOnTop`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:isWindowAlwaysOnTop`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:isWindowAlwaysOnTop";
