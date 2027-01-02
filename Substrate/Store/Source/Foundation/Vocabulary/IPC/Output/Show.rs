//! # Store::Foundation::Vocabulary::IPC::Output::Show: wire method `output:show`
//!
//! ## Contract
//!
//! - `Const`: `output:show`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `output:show`.
///
/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
/// (`output`).
pub const Const: &str = "output:show";
