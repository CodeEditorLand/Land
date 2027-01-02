//! # Store::Foundation::Vocabulary::IPC::Decorations::Set: wire method `decorations:set`
//!
//! ## Contract
//!
//! - `Const`: `decorations:set`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `decorations:set`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`decorations`).
pub const Const: &str = "decorations:set";
