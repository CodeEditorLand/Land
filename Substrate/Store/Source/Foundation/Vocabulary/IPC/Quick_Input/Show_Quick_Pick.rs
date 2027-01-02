//! # Store::Foundation::Vocabulary::IPC::Quick_Input::Show_Quick_Pick: wire method `quickInput:showQuickPick`
//!
//! ## Contract
//!
//! - `Const`: `quickInput:showQuickPick`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `quickInput:showQuickPick`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`quickInput`).
pub const Const: &str = "quickInput:showQuickPick";
