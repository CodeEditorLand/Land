//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_Environment_Paths: wire method `nativeHost:getEnvironmentPaths`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getEnvironmentPaths`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getEnvironmentPaths`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getEnvironmentPaths";
