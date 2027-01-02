//! # Store::Foundation::Vocabulary::IPC::Label::Get_Workspace: wire method `label:getWorkspace`
//!
//! ## Contract
//!
//! - `Const`: `label:getWorkspace`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `label:getWorkspace`.
///
/// Used by: Mountain (`WindServiceHandlers/Label.rs`), Wind (`label`).
pub const Const: &str = "label:getWorkspace";
