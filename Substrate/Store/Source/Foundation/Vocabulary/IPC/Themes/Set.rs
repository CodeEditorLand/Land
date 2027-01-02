//! # Store::Foundation::Vocabulary::IPC::Themes::Set: wire method `themes:set`
//!
//! ## Contract
//!
//! - `Const`: `themes:set`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `themes:set`.
///
/// Used by: Mountain (`WindServiceHandlers/Themes.rs`), Wind (`themes`).
pub const Const: &str = "themes:set";
