//! # Store::Foundation::Vocabulary::IPC::Storage::Keys: wire method `storage:keys`
//!
//! ## Contract
//!
//! - `Const`: `storage:keys`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:keys`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:keys";
