//! # Store::Foundation::Vocabulary::IPC::Native_Host::Is_Power_Save_Blocker_Started: wire method `nativeHost:isPowerSaveBlockerStarted`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:isPowerSaveBlockerStarted`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:isPowerSaveBlockerStarted`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:isPowerSaveBlockerStarted";
