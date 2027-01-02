//! # Store::Foundation::Vocabulary::IPC::Tree::Visibility_Changed: wire method `tree:visibilityChanged`
//!
//! ## Contract
//!
//! - `Const`: `tree:visibilityChanged`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:visibilityChanged`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:visibilityChanged";
