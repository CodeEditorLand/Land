//! # Store::Foundation::Vocabulary::IPC::Native_Host::Set_Title: wire method `nativeHost:setTitle`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:setTitle`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:setTitle`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:setTitle";
