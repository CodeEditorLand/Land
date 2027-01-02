//! # Store::Foundation::Vocabulary::IPC::Native_Host::Open_External: wire method `nativeHost:openExternal`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:openExternal`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:openExternal`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:openExternal";
