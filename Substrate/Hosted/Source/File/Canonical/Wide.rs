//! # Hosted::File::Reads::Canonical::Wide: UTF-16 length of an OsStr
//!
//! ## Contract
//!
//! - `Fn(<OsStr>) -> usize`: a Windows `OsStr` length in UTF-16 code units.
//!
//! ## Limits
//!
//! - Windows only.

/// A Windows `OsStr` length in UTF-16 code units.
pub(super) fn Fn(Text: &std::ffi::OsStr) -> usize {
	use std::os::windows::ffi::OsStrExt;

	Text.encode_wide().count()
}
