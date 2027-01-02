//! # Store::Foundation::Vocabulary::Marker::Payload_Polling: the `StripBackgroundPolling` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_STRIP_BACKGROUND_POLLING__`; the marker this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `StripBackgroundPolling` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Payload/StripBackgroundPolling.ts` program.
pub const Const: &str = "__LAND_STRIP_BACKGROUND_POLLING__";
