//! # Store::Foundation::Vocabulary::IPC::File::Rename: wire method `file:rename`
//!
//! ## Contract
//!
//! - `Const`: `file:rename`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:rename`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:rename";
