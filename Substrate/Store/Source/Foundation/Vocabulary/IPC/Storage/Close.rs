//! # Store::Foundation::Vocabulary::IPC::Storage::Close: wire method `storage:close`
//!
//! ## Contract
//!
//! - `Const`: `storage:close`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:close`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:close";
