//! # Store::Foundation::Vocabulary::IPC::Native_Host::Set_Background_Throttling: wire method `nativeHost:setBackgroundThrottling`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:setBackgroundThrottling`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:setBackgroundThrottling`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:setBackgroundThrottling";
