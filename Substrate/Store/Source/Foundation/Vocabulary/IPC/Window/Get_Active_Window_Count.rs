//! # Store::Foundation::Vocabulary::IPC::Window::Get_Active_Window_Count: wire method `window:getActiveWindowCount`
//!
//! ## Contract
//!
//! - `Const`: `window:getActiveWindowCount`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `window:getActiveWindowCount`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`window`).
pub const Const: &str = "window:getActiveWindowCount";
