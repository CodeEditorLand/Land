//! # Store::Foundation::Vocabulary::Marker::Payload_Eager_Activation: the `EagerExtensionActivation` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_EAGER_EXTENSION_ACTIVATION__`; the marker this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `EagerExtensionActivation` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Payload/EagerExtensionActivation.ts` program.
pub const Const: &str = "__LAND_EAGER_EXTENSION_ACTIVATION__";
