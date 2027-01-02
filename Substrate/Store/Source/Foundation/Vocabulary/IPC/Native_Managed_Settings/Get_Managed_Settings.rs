//! # Store::Foundation::Vocabulary::IPC::Native_Managed_Settings::Get_Managed_Settings: wire method `nativeManagedSettings:getManagedSettings`
//!
//! ## Contract
//!
//! - `Const`: `nativeManagedSettings:getManagedSettings`; the IPC wire method
//!   this leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeManagedSettings:getManagedSettings`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/ManagedSettings/NativeGetManaged.rs`), Wind
/// (`nativeManagedSettings`).
pub const Const: &str = "nativeManagedSettings:getManagedSettings";
