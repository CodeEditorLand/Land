//! # Store::Foundation::Vocabulary::IPC::Text::Open: wire method `text:open`
//!
//! ## Contract
//!
//! - `Const`: `text:open`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `text:open`.
///
/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
/// (`text`).
pub const Const: &str = "text:open";
