//! # Store::Foundation::Vocabulary::IPC::Output::Clear: wire method `output:clear`
//!
//! ## Contract
//!
//! - `Const`: `output:clear`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `output:clear`.
///
/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
/// (`output`).
pub const Const: &str = "output:clear";
