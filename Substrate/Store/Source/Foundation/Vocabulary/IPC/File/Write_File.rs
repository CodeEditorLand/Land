//! # Store::Foundation::Vocabulary::IPC::File::Write_File: wire method `file:writeFile`
//!
//! ## Contract
//!
//! - `Const`: `file:writeFile`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:writeFile`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:writeFile";
