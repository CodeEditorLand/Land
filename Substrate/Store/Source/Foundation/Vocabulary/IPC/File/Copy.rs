//! # Store::Foundation::Vocabulary::IPC::File::Copy: wire method `file:copy`
//!
//! ## Contract
//!
//! - `Const`: `file:copy`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:copy`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:copy";
