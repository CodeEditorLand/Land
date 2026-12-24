//! # LibraryStore::UriValue_Test::Driven: the native expectation for a drive-letter URL path

use super::*;

/// The native expectation for a drive-letter URL path.
pub(super) fn Fn(Path:&str) -> String {
	match cfg!(windows) {
		true => Path.replace('/', "\\"),

		false => format!("/{Path}"),
	}
}
