//! # Store::Foundation::Vocabulary::IPC::Decorations::Clear: wire method `decorations:clear`
//!
//! ## Contract
//!
//! - `Const`: `decorations:clear`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `decorations:clear`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`decorations`).
pub const Const: &str = "decorations:clear";
