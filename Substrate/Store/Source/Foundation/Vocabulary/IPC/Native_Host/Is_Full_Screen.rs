//! # Store::Foundation::Vocabulary::IPC::Native_Host::Is_Full_Screen: wire method `nativeHost:isFullScreen`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:isFullScreen`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:isFullScreen`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:isFullScreen";
