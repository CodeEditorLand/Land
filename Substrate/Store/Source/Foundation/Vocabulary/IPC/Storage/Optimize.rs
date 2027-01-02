//! # Store::Foundation::Vocabulary::IPC::Storage::Optimize: wire method `storage:optimize`
//!
//! ## Contract
//!
//! - `Const`: `storage:optimize`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:optimize`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:optimize";
