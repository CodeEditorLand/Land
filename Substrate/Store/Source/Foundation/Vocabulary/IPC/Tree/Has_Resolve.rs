//! # Store::Foundation::Vocabulary::IPC::Tree::Has_Resolve: wire method `tree:hasResolve`
//!
//! ## Contract
//!
//! - `Const`: `tree:hasResolve`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:hasResolve`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:hasResolve";
