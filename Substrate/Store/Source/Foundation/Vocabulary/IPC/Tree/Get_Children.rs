//! # Store::Foundation::Vocabulary::IPC::Tree::Get_Children: wire method `tree:getChildren`
//!
//! ## Contract
//!
//! - `Const`: `tree:getChildren`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:getChildren`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:getChildren";
