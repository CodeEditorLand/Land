//! # Store::Foundation::Vocabulary::Marker::Output_Folder_Catch: the output-folder catch marker in `outputServices.js`
//!
//! ## Contract
//!
//! - `Const`: `/* __LAND_OUTPUT_FOLDER_CATCH__ */`; the marker this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The output-folder catch marker in `outputServices.js`.
///
/// Used by: Rest (`Rewrite::Resource::OutputFolder`).
pub const Const: &str = "/* __LAND_OUTPUT_FOLDER_CATCH__ */";
