//! # Store::Foundation::Vocabulary::Marker::Payload_Part_Z: the `PartZIndex` payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_PART_ZINDEX__`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `PartZIndex` payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the `Payload/PartZIndex.ts`
/// program. The payload is currently disabled in
/// `Rewrite::Shapes::Payload::Table::Payload_Table::Disabled`, so this
/// marker is not emitted until `"PartZIndex"` is removed from that list.
pub const Const: &str = "__LAND_PART_ZINDEX__";
