//! # LibraryStore::Build::Emit::Unquoted

/// The bare text of a string-literal token passed to `Registry!`.
pub(super) fn Fn(Text: &str) -> &str {
	Text.strip_prefix('"')
		.and_then(|Rest| Rest.strip_suffix('"'))
		.unwrap_or(Text)
}

use super::*;
