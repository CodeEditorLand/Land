//! # Store::Foundation::Vocabulary::IPC::Storage::Log_Storage: wire method `storage:logStorage`
//!
//! ## Contract
//!
//! - `Const`: `storage:logStorage`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:logStorage`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:logStorage";
