//! # Store::Foundation::Vocabulary::Marker::Payload_Terminal_GPU: the terminal GPU-layer stylesheet marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_TERMINAL_GPU_LAYER__`; the marker this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The terminal GPU-layer stylesheet marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload::Files`), the
/// `Style/TerminalGPULayer.css` sheet.
pub const Const: &str = "__LAND_TERMINAL_GPU_LAYER__";
