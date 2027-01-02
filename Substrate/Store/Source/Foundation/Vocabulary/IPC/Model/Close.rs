//! # Store::Foundation::Vocabulary::IPC::Model::Close: wire method `model:close`
//!
//! ## Contract
//!
//! - `Const`: `model:close`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `model:close`.
///
/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
/// (`model`).
pub const Const: &str = "model:close";
