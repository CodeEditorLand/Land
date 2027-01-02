//! # Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Dev_Tools: wire method `nativeHost:toggleDevTools`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:toggleDevTools`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:toggleDevTools`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:toggleDevTools";
