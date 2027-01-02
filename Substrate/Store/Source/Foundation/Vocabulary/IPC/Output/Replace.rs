//! # Store::Foundation::Vocabulary::IPC::Output::Replace: wire method `output:replace`
//!
//! ## Contract
//!
//! - `Const`: `output:replace`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `output:replace`.
///
/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
/// (`output`).
pub const Const: &str = "output:replace";
