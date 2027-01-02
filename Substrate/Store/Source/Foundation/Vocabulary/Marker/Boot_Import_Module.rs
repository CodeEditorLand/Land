//! # Store::Foundation::Vocabulary::Marker::Boot_Import_Module: the boot mark before the workbench module import
//!
//! ## Contract
//!
//! - `Const`: `land:wb:importModule`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The boot mark before the workbench module import.
///
/// Used by: Rest (`Boot/ImportModule.ts`).
pub const Const: &str = "land:wb:importModule";
