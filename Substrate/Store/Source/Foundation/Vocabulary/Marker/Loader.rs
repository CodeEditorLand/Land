//! # Store::Foundation::Vocabulary::Marker::Loader: the loader's base-URL marker in `workbench.js`
//!
//! ## Contract
//!
//! - `Const`: `/* __LAND_WORKBENCH_BASE_URL_REWRITTEN__ */`; the marker this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The loader's base-URL marker in `workbench.js`.
///
/// Used by: Rest (`Rewrite::Resource::Loader`).
pub const Const: &str = "/* __LAND_WORKBENCH_BASE_URL_REWRITTEN__ */";
