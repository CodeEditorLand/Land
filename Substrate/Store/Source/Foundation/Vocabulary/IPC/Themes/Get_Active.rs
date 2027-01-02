//! # Store::Foundation::Vocabulary::IPC::Themes::Get_Active: wire method `themes:getActive`
//!
//! ## Contract
//!
//! - `Const`: `themes:getActive`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `themes:getActive`.
///
/// Used by: Mountain (`WindServiceHandlers/Themes.rs`), Wind (`themes`).
pub const Const: &str = "themes:getActive";
