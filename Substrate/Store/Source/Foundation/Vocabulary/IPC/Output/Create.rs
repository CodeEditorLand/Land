//! # Store::Foundation::Vocabulary::IPC::Output::Create: wire method `output:create`
//!
//! ## Contract
//!
//! - `Const`: `output:create`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `output:create`.
///
/// Used by: Mountain (`WindServiceHandlers/Output/OutputRouter.rs`), Wind
/// (`output`).
pub const Const: &str = "output:create";
