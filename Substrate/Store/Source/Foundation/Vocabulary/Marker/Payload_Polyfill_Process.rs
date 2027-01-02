//! # Store::Foundation::Vocabulary::Marker::Payload_Polyfill_Process: the `process` shim payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_POLYFILL_PROCESS__`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `process` shim payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the `Polyfill/Process.ts`
/// bundle.
pub const Const: &str = "__LAND_POLYFILL_PROCESS__";
