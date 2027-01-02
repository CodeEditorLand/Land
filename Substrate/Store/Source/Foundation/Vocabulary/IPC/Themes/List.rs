//! # Store::Foundation::Vocabulary::IPC::Themes::List: wire method `themes:list`
//!
//! ## Contract
//!
//! - `Const`: `themes:list`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `themes:list`.
///
/// Used by: Mountain (`WindServiceHandlers/Themes.rs`), Wind (`themes`).
pub const Const: &str = "themes:list";
