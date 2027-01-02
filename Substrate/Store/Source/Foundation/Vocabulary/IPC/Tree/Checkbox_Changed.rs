//! # Store::Foundation::Vocabulary::IPC::Tree::Checkbox_Changed: wire method `tree:checkboxChanged`
//!
//! ## Contract
//!
//! - `Const`: `tree:checkboxChanged`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:checkboxChanged`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:checkboxChanged";
