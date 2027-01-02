//! # Store::Foundation::Vocabulary::IPC::Native_Host::Is_Port_Free: wire method `nativeHost:isPortFree`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:isPortFree`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:isPortFree`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:isPortFree";
