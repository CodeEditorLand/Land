//! # Store::Foundation::Vocabulary::IPC::Native_Host::Is_On_Battery_Power: wire method `nativeHost:isOnBatteryPower`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:isOnBatteryPower`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:isOnBatteryPower`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:isOnBatteryPower";
