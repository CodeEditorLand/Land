//! # Store::Foundation::Vocabulary::IPC::File::Read_File: wire method `file:readFile`
//!
//! ## Contract
//!
//! - `Const`: `file:readFile`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:readFile`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:readFile";
