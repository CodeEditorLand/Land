//! # Store::Foundation::Vocabulary::IPC::Storage::Update_Items: wire method `storage:updateItems`
//!
//! ## Contract
//!
//! - `Const`: `storage:updateItems`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:updateItems`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:updateItems";
