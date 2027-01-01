//! # Spatial::Path::Native: native separator spelling of a URI-form path
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Cow<'_, str>` MUST convert `/` to `\` when the compile
//!   target uses `\` as its path separator and return the text borrowed
//!   unchanged otherwise.
//!
//! ## Limits
//!
//! - Separator conversion only; callers strip a URI drive root with
//!   `Strip_Drive_Root` where the target needs it. Non-Windows builds compile
//!   out the replacement entirely; Windows borrows when no `/` is present.

/// Converts `/` separators to the compile target's native separator.
#[cfg(windows)]
pub fn Fn(Text:&str) -> std::borrow::Cow<'_, str> {

	if Text.contains('/') {
		std::borrow::Cow::Owned(Text.replace('/', "\\"))
	} else {
		std::borrow::Cow::Borrowed(Text)
	}
}

/// Targets that already use `/` borrow the input unchanged.
#[cfg(not(windows))]
pub fn Fn(Text:&str) -> std::borrow::Cow<'_, str> {

	std::borrow::Cow::Borrowed(Text)
}
