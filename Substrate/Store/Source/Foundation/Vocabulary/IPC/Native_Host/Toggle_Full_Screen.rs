//! # Store::Foundation::Vocabulary::IPC::Native_Host::Toggle_Full_Screen: wire method `nativeHost:toggleFullScreen`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:toggleFullScreen`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:toggleFullScreen`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:toggleFullScreen";
