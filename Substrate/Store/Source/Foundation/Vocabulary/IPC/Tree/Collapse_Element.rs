//! # Store::Foundation::Vocabulary::IPC::Tree::Collapse_Element: wire method `tree:collapseElement`
//!
//! ## Contract
//!
//! - `Const`: `tree:collapseElement`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:collapseElement`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:collapseElement";
