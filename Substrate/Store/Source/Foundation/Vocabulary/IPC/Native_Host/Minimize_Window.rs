//! # Store::Foundation::Vocabulary::IPC::Native_Host::Minimize_Window: wire method `nativeHost:minimizeWindow`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:minimizeWindow`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:minimizeWindow`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:minimizeWindow";
