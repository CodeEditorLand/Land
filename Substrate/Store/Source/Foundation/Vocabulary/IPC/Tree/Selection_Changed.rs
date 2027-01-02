//! # Store::Foundation::Vocabulary::IPC::Tree::Selection_Changed: wire method `tree:selectionChanged`
//!
//! ## Contract
//!
//! - `Const`: `tree:selectionChanged`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:selectionChanged`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:selectionChanged";
