//! # Store::Foundation::Vocabulary::IPC::Native_Host::Is_Admin: wire method `nativeHost:isAdmin`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:isAdmin`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:isAdmin`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:isAdmin";
