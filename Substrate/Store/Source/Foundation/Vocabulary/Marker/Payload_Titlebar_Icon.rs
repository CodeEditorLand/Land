//! # Store::Foundation::Vocabulary::Marker::Payload_Titlebar_Icon: the `TitlebarIcon` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_TITLEBAR_ICON__`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `TitlebarIcon` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Payload/TitlebarIcon.ts` program.
pub const Const: &str = "__LAND_TITLEBAR_ICON__";
