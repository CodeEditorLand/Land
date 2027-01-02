//! # Store::Foundation::Vocabulary::Marker::Icon_Stylesheet: the icon-stylesheet URL rewrite marker in `iconsStyleSheet.js`
//!
//! ## Contract
//!
//! - `Const`: `/* __LAND_ICONS_STYLESHEET_URL_REWRITE_V2__ */`; the marker this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The icon-stylesheet URL rewrite marker in `iconsStyleSheet.js`.
///
/// Used by: Rest (`Rewrite::Resource::Icon`).
pub const Const: &str = "/* __LAND_ICONS_STYLESHEET_URL_REWRITE_V2__ */";
