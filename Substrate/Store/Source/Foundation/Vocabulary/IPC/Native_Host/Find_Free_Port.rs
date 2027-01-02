//! # Store::Foundation::Vocabulary::IPC::Native_Host::Find_Free_Port: wire method `nativeHost:findFreePort`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:findFreePort`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:findFreePort`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:findFreePort";
