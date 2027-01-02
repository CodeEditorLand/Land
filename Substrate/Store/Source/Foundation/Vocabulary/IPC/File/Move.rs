//! # Store::Foundation::Vocabulary::IPC::File::Move: wire method `file:move`
//!
//! ## Contract
//!
//! - `Const`: `file:move`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:move`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:move";
