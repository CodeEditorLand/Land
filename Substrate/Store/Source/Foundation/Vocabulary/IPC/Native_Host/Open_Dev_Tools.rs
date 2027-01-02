//! # Store::Foundation::Vocabulary::IPC::Native_Host::Open_Dev_Tools: wire method `nativeHost:openDevTools`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:openDevTools`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:openDevTools`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:openDevTools";
