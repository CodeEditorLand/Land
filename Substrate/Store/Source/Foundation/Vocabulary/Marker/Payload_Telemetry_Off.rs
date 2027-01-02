//! # Store::Foundation::Vocabulary::Marker::Payload_Telemetry_Off: the `TelemetryConsentOff` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_TELEMETRY_CONSENT_OFF__`; the marker this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `TelemetryConsentOff` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Payload/TelemetryConsentOff.ts` program.
pub const Const: &str = "__LAND_TELEMETRY_CONSENT_OFF__";
