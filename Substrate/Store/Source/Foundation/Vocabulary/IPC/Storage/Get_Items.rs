//! # Store::Foundation::Vocabulary::IPC::Storage::Get_Items: wire method `storage:getItems`
//!
//! ## Contract
//!
//! - `Const`: `storage:getItems`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:getItems`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:getItems";
