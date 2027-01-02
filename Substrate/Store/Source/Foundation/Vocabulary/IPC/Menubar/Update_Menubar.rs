//! # Store::Foundation::Vocabulary::IPC::Menubar::Update_Menubar: wire method `menubar:updateMenubar`
//!
//! ## Contract
//!
//! - `Const`: `menubar:updateMenubar`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `menubar:updateMenubar`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`menubar`).
pub const Const: &str = "menubar:updateMenubar";
