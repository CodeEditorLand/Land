//! # LibraryStore::URIValue_Test::Driven: the native expectation for a drive-letter URL path

/// The native expectation for a drive-letter URL path.
pub(super) fn Fn(Path: &str) -> String {
	match cfg!(windows) {
		true => Path.replace('/', "\\"),

		false => format!("/{Path}"),
	}
}

use super::*;
