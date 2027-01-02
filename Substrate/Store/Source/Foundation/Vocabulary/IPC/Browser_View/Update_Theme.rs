//! # Store::Foundation::Vocabulary::IPC::Browser_View::Update_Theme: wire method `browserView:updateTheme`
//!
//! ## Contract
//!
//! - `Const`: `browserView:updateTheme`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `browserView:updateTheme`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`browserView`).
pub const Const: &str = "browserView:updateTheme";
