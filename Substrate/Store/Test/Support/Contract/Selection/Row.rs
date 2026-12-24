//! # LibraryStore::Test::Support::Contract::Selection::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

use super::Composition::Fn as Composition;
use super::Capability::Fn as Capability;

/// The two compositions and the capability rows of the fixture.
pub fn Fn()
-> (Vec<LibraryStore::Contract::Composition::Type>, Vec<LibraryStore::Contract::Capability::Type>) {
	(
		vec![
			Composition(
				"Desktop+Sky",
				&["CommandRelay", "Window", "DocumentService"],
				&[],
			),
			Composition("Headless", &[], &["files"]),
		],
		vec![
			Capability("CommandRelay", ""),
			Capability("Window", ""),
			Capability("DocumentService", "files"),
		],
	)
}
