//! # Store::Foundation::Vocabulary::IPC::File::Delete: wire method `file:delete`
//!
//! ## Contract
//!
//! - `Const`: `file:delete`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:delete`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:delete";
