//! # Store::Foundation::Vocabulary::IPC::Model::Set_Readonly: wire method `model:setReadonly`
//!
//! ## Contract
//!
//! - `Const`: `model:setReadonly`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `model:setReadonly`.
///
/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
/// (`model`).
pub const Const: &str = "model:setReadonly";
