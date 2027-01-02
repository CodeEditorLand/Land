//! # Store::Foundation::Vocabulary::Marker::Payload_Lazy_Paint: the `DisableLazyPaint` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_DISABLE_LAZY_PAINT__`; the marker this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `DisableLazyPaint` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Payload/DisableLazyPaint.ts` program.
pub const Const: &str = "__LAND_DISABLE_LAZY_PAINT__";
