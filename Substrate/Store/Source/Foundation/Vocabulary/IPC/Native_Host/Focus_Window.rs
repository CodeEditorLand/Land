//! # Store::Foundation::Vocabulary::IPC::Native_Host::Focus_Window: wire method `nativeHost:focusWindow`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:focusWindow`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:focusWindow`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:focusWindow";
