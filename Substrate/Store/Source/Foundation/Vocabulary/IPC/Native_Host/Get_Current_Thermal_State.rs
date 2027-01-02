//! # Store::Foundation::Vocabulary::IPC::Native_Host::Get_Current_Thermal_State: wire method `nativeHost:getCurrentThermalState`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:getCurrentThermalState`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:getCurrentThermalState`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:getCurrentThermalState";
