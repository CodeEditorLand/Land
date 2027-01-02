//! # Store::Foundation::Vocabulary::IPC::Native_Host::Reload: wire method `nativeHost:reload`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:reload`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:reload`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:reload";
