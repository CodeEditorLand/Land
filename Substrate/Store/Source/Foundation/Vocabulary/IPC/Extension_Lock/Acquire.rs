//! # Store::Foundation::Vocabulary::IPC::Extension_Lock::Acquire: wire method `extensionLock:acquire`
//!
//! ## Contract
//!
//! - `Const`: `extensionLock:acquire`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensionLock:acquire`.
///
/// Used by: Mountain (`WindServiceHandlers/ExtensionLock/Acquire.rs`),
/// Wind (`extensionLock`).
pub const Const: &str = "extensionLock:acquire";
