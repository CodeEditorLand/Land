//! # LibraryStore::URIValue_Test::Rooted: the native expectation for a POSIX-rooted URL path

/// The native expectation for a POSIX-rooted URL path.
pub(super) fn Fn(Path: &str) -> String {
	match cfg!(windows) {
		true => format!("\\{}", Path.replace('/', "\\")),

		false => format!("/{Path}"),
	}
}

use super::*;
