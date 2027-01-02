//! # Store::Foundation::Vocabulary::IPC::Label::Get_Base: wire method `label:getBase`
//!
//! ## Contract
//!
//! - `Const`: `label:getBase`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `label:getBase`.
///
/// Used by: Mountain (`WindServiceHandlers/Label.rs`), Wind (`label`).
pub const Const: &str = "label:getBase";
