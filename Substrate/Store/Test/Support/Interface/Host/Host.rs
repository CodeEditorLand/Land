//! # LibraryStore::Test::Support::Interface::Host::Host: Host fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Host` fixture.

/// One host row.
pub fn Fn(
	ID: &str,

	Root: &str,

	FrontendDist: &str,
) -> LibraryStore::Interface::Host::Type {
	LibraryStore::Interface::Host::Type {
		FrontendDist: String::from(FrontendDist),

		ID: String::from(ID),

		Root: String::from(Root),
	}
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
