//! # Store::Foundation::Vocabulary::Marker::Payload_Polyfill_Telemetry: the polyfill telemetry hook payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_POLYFILL_TELEMETRY_LOADED__`; the marker this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The polyfill telemetry hook payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the `Polyfill/Telemetry.ts`
/// bundle.
pub const Const: &str = "__LAND_POLYFILL_TELEMETRY_LOADED__";
