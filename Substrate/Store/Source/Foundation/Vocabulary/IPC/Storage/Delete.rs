//! # Store::Foundation::Vocabulary::IPC::Storage::Delete: wire method `storage:delete`
//!
//! ## Contract
//!
//! - `Const`: `storage:delete`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:delete`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:delete";
