//! # Store::Foundation::Vocabulary::IPC::Native_Host::Relaunch: wire method `nativeHost:relaunch`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:relaunch`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:relaunch`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:relaunch";
