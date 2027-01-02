//! # Store::Foundation::Vocabulary::IPC::File::Exists: wire method `file:exists`
//!
//! ## Contract
//!
//! - `Const`: `file:exists`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:exists`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:exists";
