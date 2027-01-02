//! # Store::Foundation::Vocabulary::IPC::Native_Host::Notify_Ready: wire method `nativeHost:notifyReady`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:notifyReady`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:notifyReady`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:notifyReady";
