//! # Store::Foundation::Vocabulary::Marker::Payload_Polyfill_File_Protocol: the `vscode-file://` / protocol fetch shim payload marker
//!
//! ## Contract
//!
//! - `Const`: `__LAND_POLYFILL_FILE_PROTOCOL__`; the marker this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `vscode-file://` / protocol fetch shim payload marker.
///
/// Used by: Rest (`Rewrite::Shapes::Payload`), the
/// `Polyfill/FileProtocol.ts` bundle.
pub const Const: &str = "__LAND_POLYFILL_FILE_PROTOCOL__";
