//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_Process_ID: wire method `nativeHost:getProcessId`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getProcessId`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getProcessId`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getProcessId";
