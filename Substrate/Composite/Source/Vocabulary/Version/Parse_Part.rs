//! # Composite::Vocabulary::Version::Parse_Part: Parse_Part

/// Parse one canonical decimal component.
pub(in crate::Vocabulary::Version) fn Fn(Part:&str) -> Option<u32> {

	if Part.is_empty() || !Part.bytes().all(|Each| Each.is_ascii_digit()) {
		return None;
	}

	if Part.len() > 1 && Part.starts_with('0') {
		return None;
	}

	Part.parse::<u32>().ok()
}

use crate::Vocabulary::Version::Version::VersionVersion as Version;
