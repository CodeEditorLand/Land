//! # Store::Foundation::Vocabulary::IPC::Model::Get: wire method `model:get`
//!
//! ## Contract
//!
//! - `Const`: `model:get`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `model:get`.
///
/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
/// (`model`).
pub const Const: &str = "model:get";
