//! # Store::Foundation::Vocabulary::IPC::Tree::Expand_Element: wire method `tree:expandElement`
//!
//! ## Contract
//!
//! - `Const`: `tree:expandElement`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:expandElement`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:expandElement";
