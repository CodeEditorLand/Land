//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_OS_Properties: wire method `nativeHost:getOSProperties`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getOSProperties`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getOSProperties`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getOSProperties";
