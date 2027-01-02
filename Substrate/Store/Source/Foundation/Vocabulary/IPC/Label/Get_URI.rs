//! # Store::Foundation::Vocabulary::IPC::Label::Get_URI: wire method `label:getUri`
//!
//! ## Contract
//!
//! - `Const`: `label:getUri`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `label:getUri`.
///
/// Used by: Mountain (`WindServiceHandlers/Label.rs`), Wind (`label`).
pub const Const: &str = "label:getUri";
