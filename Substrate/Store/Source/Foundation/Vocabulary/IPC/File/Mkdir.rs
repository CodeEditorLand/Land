//! # Store::Foundation::Vocabulary::IPC::File::Mkdir: wire method `file:mkdir`
//!
//! ## Contract
//!
//! - `Const`: `file:mkdir`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:mkdir`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:mkdir";
