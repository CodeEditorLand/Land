//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_Active_Window_ID: wire method `nativeHost:getActiveWindowId`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getActiveWindowId`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getActiveWindowId`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getActiveWindowId";
