//! # Store::Foundation::Vocabulary::Marker::Boot_Import_Done: the boot mark after the workbench module import
//!
//! ## Contract
//!
//! - `Const`: `land:wb:importDone`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The boot mark after the workbench module import.
///
/// Used by: Rest (`Boot/ImportDone.ts`).
pub const Const: &str = "land:wb:importDone";
