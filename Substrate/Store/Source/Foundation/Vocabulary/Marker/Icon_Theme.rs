//! # Store::Foundation::Vocabulary::Marker::Icon_Theme: the file-icon-theme URL rewrite marker in `fileIconThemeData.js`
//!
//! ## Contract
//!
//! - `Const`: `/* __LAND_FILE_ICON_THEME_URL_REWRITE_V2__ */`; the marker this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The file-icon-theme URL rewrite marker in `fileIconThemeData.js`.
///
/// Used by: Rest (`Rewrite::Resource::Icon`).
pub const Const: &str = "/* __LAND_FILE_ICON_THEME_URL_REWRITE_V2__ */";
