//! # Store::Foundation::Vocabulary::IPC::Storage::Get: wire method `storage:get`
//!
//! ## Contract
//!
//! - `Const`: `storage:get`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:get`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:get";
