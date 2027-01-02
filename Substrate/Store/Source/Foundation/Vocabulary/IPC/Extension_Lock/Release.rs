//! # Store::Foundation::Vocabulary::IPC::Extension_Lock::Release: wire method `extensionLock:release`
//!
//! ## Contract
//!
//! - `Const`: `extensionLock:release`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensionLock:release`.
///
/// Used by: Mountain (`WindServiceHandlers/ExtensionLock/Release.rs`),
/// Wind (`extensionLock`).
pub const Const: &str = "extensionLock:release";
