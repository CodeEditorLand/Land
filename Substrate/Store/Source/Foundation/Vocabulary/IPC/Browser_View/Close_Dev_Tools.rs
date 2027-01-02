//! # Store::Foundation::Vocabulary::IPC::Browser_View::Close_Dev_Tools: wire method `browserView:closeDevTools`
//!
//! ## Contract
//!
//! - `Const`: `browserView:closeDevTools`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `browserView:closeDevTools`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`browserView`).
pub const Const: &str = "browserView:closeDevTools";
