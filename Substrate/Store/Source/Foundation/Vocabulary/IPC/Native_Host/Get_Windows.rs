//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_Windows: wire method `nativeHost:getWindows`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getWindows`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getWindows`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getWindows";
