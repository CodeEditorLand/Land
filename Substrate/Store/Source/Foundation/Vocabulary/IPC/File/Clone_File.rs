//! # Store::Foundation::Vocabulary::IPC::File::Clone_File: wire method `file:cloneFile`
//!
//! ## Contract
//!
//! - `Const`: `file:cloneFile`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:cloneFile`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:cloneFile";
