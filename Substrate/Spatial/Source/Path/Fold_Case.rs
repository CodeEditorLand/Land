//! # Spatial::Path::Fold_Case: fold path text for case-insensitive comparison
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Cow<'_, str>` MUST return the Unicode-lowercased text when
//!   `Ignore_Case::Const` is `true` and borrow the input unchanged when it is
//!   `false`.
//!
//! ## Limits
//!
//! - One compile-time target policy; Linux builds compile out the lowercase
//!   allocation entirely. Unicode lowercasing matches JavaScript `toLowerCase`
//!   used by the VS Code comparison-key policy.

/// Folds path text to lower case only on targets that ignore path case.
#[cfg(not(target_os = "linux"))]
pub fn Fn(Text:&str) -> std::borrow::Cow<'_, str> {

	std::borrow::Cow::Owned(Text.to_lowercase())
}

/// Linux compares paths case-sensitively: borrow the input unchanged.
#[cfg(target_os = "linux")]
pub fn Fn(Text:&str) -> std::borrow::Cow<'_, str> {

	std::borrow::Cow::Borrowed(Text)
}
