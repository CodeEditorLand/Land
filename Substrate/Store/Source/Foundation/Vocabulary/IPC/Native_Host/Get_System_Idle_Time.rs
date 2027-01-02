//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_System_Idle_Time: wire method `nativeHost:getSystemIdleTime`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getSystemIdleTime`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getSystemIdleTime`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getSystemIdleTime";
