//! # Store::Foundation::Vocabulary::IPC::Storage::Is_Used: wire method `storage:isUsed`
//!
//! ## Contract
//!
//! - `Const`: `storage:isUsed`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:isUsed`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:isUsed";
