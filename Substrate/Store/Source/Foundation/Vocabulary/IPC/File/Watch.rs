//! # Store::Foundation::Vocabulary::IPC::File::Watch: wire method `file:watch`
//!
//! ## Contract
//!
//! - `Const`: `file:watch`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:watch`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:watch";
