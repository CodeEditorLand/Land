//! # Store::Foundation::Vocabulary::IPC::Model::Open: wire method `model:open`
//!
//! ## Contract
//!
//! - `Const`: `model:open`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `model:open`.
///
/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
/// (`model`).
pub const Const: &str = "model:open";
