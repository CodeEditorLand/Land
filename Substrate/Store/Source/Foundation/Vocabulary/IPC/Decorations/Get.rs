//! # Store::Foundation::Vocabulary::IPC::Decorations::Get: wire method `decorations:get`
//!
//! ## Contract
//!
//! - `Const`: `decorations:get`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `decorations:get`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`decorations`).
pub const Const: &str = "decorations:get";
