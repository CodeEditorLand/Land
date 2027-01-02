//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Statistics: wire method `nativeHost:getOSStatistics`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getOSStatistics`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getOSStatistics`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getOSStatistics";
