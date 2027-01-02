//! # Store::Foundation::Vocabulary::IPC::Native::Show_Item_In_Folder: wire method `native:showItemInFolder`
//!
//! ## Contract
//!
//! - `Const`: `native:showItemInFolder`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `native:showItemInFolder`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`native`).
pub const Const: &str = "native:showItemInFolder";
