//! # Store::Foundation::Vocabulary::IPC::File::Readdir: wire method `file:readdir`
//!
//! ## Contract
//!
//! - `Const`: `file:readdir`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:readdir`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:readdir";
