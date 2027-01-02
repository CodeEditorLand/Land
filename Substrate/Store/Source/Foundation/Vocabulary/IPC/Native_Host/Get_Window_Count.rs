//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_Window_Count: wire method `nativeHost:getWindowCount`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getWindowCount`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getWindowCount`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getWindowCount";
