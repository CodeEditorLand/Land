//! # Store::Foundation::Vocabulary::IPC::File::Write: wire method `file:write`
//!
//! ## Contract
//!
//! - `Const`: `file:write`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:write`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:write";
