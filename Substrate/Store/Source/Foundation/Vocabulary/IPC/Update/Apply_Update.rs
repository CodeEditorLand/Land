//! # Store::Foundation::Vocabulary::IPC::Update::Apply_Update: wire method `update:applyUpdate`
//!
//! ## Contract
//!
//! - `Const`: `update:applyUpdate`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `update:applyUpdate`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`update`).
pub const Const: &str = "update:applyUpdate";
