//! # Store::Foundation::Vocabulary::IPC::URL::Open_External: wire method `url:openExternal`
//!
//! ## Contract
//!
//! - `Const`: `url:openExternal`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `url:openExternal`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/OpenExternal.rs`),
/// Wind (`url`).
pub const Const: &str = "url:openExternal";
