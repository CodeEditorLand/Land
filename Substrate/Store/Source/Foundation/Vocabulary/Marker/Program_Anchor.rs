//! # Store::Foundation::Vocabulary::Marker::Program_Anchor: the placeholder a template program uses for the matched source text
//!
//! ## Contract
//!
//! - `Const`: `__LAND_ANCHOR__`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The placeholder a template program uses for the matched source text.
///
/// Used by: Rest (`Rewrite::Shapes::Program`, the `Checkpoint` and
/// `Boot/Main` TS programs).
pub const Const: &str = "__LAND_ANCHOR__";
