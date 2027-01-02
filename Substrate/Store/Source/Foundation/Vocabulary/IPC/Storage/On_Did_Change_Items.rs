//! # Store::Foundation::Vocabulary::IPC::Storage::On_Did_Change_Items: wire method `storage:onDidChangeItems`
//!
//! ## Contract
//!
//! - `Const`: `storage:onDidChangeItems`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:onDidChangeItems`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:onDidChangeItems";
