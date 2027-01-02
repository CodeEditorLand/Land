//! # Hosted::File::Reads::Canonical::Valid: whether a component is regular-safe
//!
//! ## Contract
//!
//! - `Fn(<OsStr>) -> bool`: whether one path component keeps its meaning
//!   outside the verbatim form.
//!
//! ## Limits
//!
//! - Windows only.

/// Whether one path component keeps its meaning outside the verbatim form.
pub(super) fn Fn(Name: &std::ffi::OsStr) -> bool {
	if Name.len() > 255 && super::Wide::Fn(Name) > 255 {
		return false;
	}

	let Some(Text) = Name.to_str() else {
		return false;
	};

	let Bytes = Text.as_bytes();

	if Bytes.is_empty() {
		return false;
	}

	if Bytes.iter().any(|Each| {
		matches!(
			*Each,
			0..=31
				| b'<'
				| b'>'
				| b':'
				| b'"'
				| b'/'
				| b'\\'
				| b'|'
				| b'?'
				| b'*'
		)
	}) {
		return false;
	}

	!matches!(Bytes.last(), Some(b' ' | b'.'))
}
