//! # Store::Foundation::Vocabulary::IPC::Native_Host::Close_Window: wire method `nativeHost:closeWindow`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:closeWindow`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:closeWindow`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:closeWindow";
