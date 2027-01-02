//! # Store::Foundation::Vocabulary::IPC::Browser_View::Get_Browser_Views: wire method `browserView:getBrowserViews`
//!
//! ## Contract
//!
//! - `Const`: `browserView:getBrowserViews`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `browserView:getBrowserViews`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`browserView`).
pub const Const: &str = "browserView:getBrowserViews";
