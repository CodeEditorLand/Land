//! # Store::Foundation::Vocabulary::IPC::File::Open: wire method `file:open`
//!
//! ## Contract
//!
//! - `Const`: `file:open`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:open`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:open";
