//! # Store::Foundation::Vocabulary::IPC::Window::Set_Title: wire method `window:setTitle`
//!
//! ## Contract
//!
//! - `Const`: `window:setTitle`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `window:setTitle`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`window`).
pub const Const: &str = "window:setTitle";
