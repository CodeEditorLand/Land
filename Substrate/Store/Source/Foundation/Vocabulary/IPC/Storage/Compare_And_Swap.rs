//! # Store::Foundation::Vocabulary::IPC::Storage::Compare_And_Swap: wire method `storage:compareAndSwap`
//!
//! ## Contract
//!
//! - `Const`: `storage:compareAndSwap`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `storage:compareAndSwap`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`storage`).
pub const Const: &str = "storage:compareAndSwap";
