//! # Store::Foundation::Vocabulary::Marker::Boot: the `Boot` marker: the workbench's boot programs already ran
//!
//! ## Contract
//!
//! - `Const`: `land:wb:main`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `Boot` marker: the workbench's boot programs already ran.
///
/// Used by: Rest (`Rewrite::Shapes::Program::Boot`), the `Boot/Main.ts`
/// program.
pub const Const: &str = "land:wb:main";
