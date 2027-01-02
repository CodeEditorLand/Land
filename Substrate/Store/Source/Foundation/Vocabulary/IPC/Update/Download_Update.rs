//! # Store::Foundation::Vocabulary::IPC::Update::Download_Update: wire method `update:downloadUpdate`
//!
//! ## Contract
//!
//! - `Const`: `update:downloadUpdate`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `update:downloadUpdate`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`update`).
pub const Const: &str = "update:downloadUpdate";
