//! # Store::Foundation::Vocabulary::Marker::Payload_Mac_Titlebar: the `MacTitlebarOffset` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_MAC_TITLEBAR_OFFSET__`; the marker this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `MacTitlebarOffset` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Payload/MacTitlebarOffset.ts` program.
pub const Const: &str = "__LAND_MAC_TITLEBAR_OFFSET__";
