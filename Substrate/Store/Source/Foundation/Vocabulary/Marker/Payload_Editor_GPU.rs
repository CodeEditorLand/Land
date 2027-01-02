//! # Store::Foundation::Vocabulary::Marker::Payload_Editor_GPU: the editor GPU-layer stylesheet marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_EDITOR_GPU_LAYER__`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The editor GPU-layer stylesheet marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload::Files`), the
/// `Style/EditorGPULayer.css` sheet.
pub const Const: &str = "__LAND_EDITOR_GPU_LAYER__";
