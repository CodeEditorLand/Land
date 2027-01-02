//! # Store::Foundation::Vocabulary::IPC::Output::Dispose: wire method `output:dispose`
//!
//! ## Contract
//!
//! - `Const`: `output:dispose`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `output:dispose`.
///
/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
/// (`output`).
pub const Const: &str = "output:dispose";
