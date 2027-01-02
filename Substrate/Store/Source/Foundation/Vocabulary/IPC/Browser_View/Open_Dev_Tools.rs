//! # Store::Foundation::Vocabulary::IPC::Browser_View::Open_Dev_Tools: wire method `browserView:openDevTools`
//!
//! ## Contract
//!
//! - `Const`: `browserView:openDevTools`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `browserView:openDevTools`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`browserView`).
pub const Const: &str = "browserView:openDevTools";
