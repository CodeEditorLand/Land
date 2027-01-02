//! # Store::Foundation::Vocabulary::Marker::Titlebar_Drag: the `Drag` marker: the titlebar drag-region stamp already ran
//!
//! ## Contract
//!
//! - `Const`: `land:titlebar:drag`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `Drag` marker: the titlebar drag-region stamp already ran.
///
/// Used by: Rest (`Rewrite::Shapes::Program::Drag`), the `Drag/Titlebar.ts`
/// program.
pub const Const: &str = "land:titlebar:drag";
