//! # Store::Foundation::Vocabulary::IPC::Storage::Set: wire method `storage:set`
//!
//! ## Contract
//!
//! - `Const`: `storage:set`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:set`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:set";
