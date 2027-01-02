//! # Store::Foundation::Vocabulary::IPC::Native_Host::Set_Represented_Filename: wire method `nativeHost:setRepresentedFilename`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:setRepresentedFilename`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:setRepresentedFilename`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:setRepresentedFilename";
