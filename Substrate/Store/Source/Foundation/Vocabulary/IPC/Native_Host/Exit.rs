//! # Store::Foundation::Vocabulary::IPC::Native_Host::Exit: wire method `nativeHost:exit`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:exit`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:exit`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:exit";
