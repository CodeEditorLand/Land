//! # Store::Foundation::Vocabulary::Marker::Payload_Eager_Lifecycle: the `EagerLifecyclePhase` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_EAGER_LIFECYCLE_PHASE__`; the marker this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `EagerLifecyclePhase` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Payload/EagerLifecyclePhase.ts` program.
pub const Const: &str = "__LAND_EAGER_LIFECYCLE_PHASE__";
