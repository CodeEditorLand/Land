//! # Store::Foundation::Vocabulary::IPC::Native::Open_External: wire method `native:openExternal`
//!
//! ## Contract
//!
//! - `Const`: `native:openExternal`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `native:openExternal`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`native`).
pub const Const: &str = "native:openExternal";
