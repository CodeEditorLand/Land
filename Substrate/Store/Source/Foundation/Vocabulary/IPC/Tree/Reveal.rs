//! # Store::Foundation::Vocabulary::IPC::Tree::Reveal: wire method `tree:reveal`
//!
//! ## Contract
//!
//! - `Const`: `tree:reveal`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tree:reveal`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tree`).
pub const Const: &str = "tree:reveal";
