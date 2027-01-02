//! # Store::Foundation::Vocabulary::IPC::Themes::Get_Color_Theme: wire method `themes:getColorTheme`
//!
//! ## Contract
//!
//! - `Const`: `themes:getColorTheme`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `themes:getColorTheme`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`themes`).
pub const Const: &str = "themes:getColorTheme";
