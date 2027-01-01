//! # LibraryStore::Test::Support::Interface::Host::Entry: Entry fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Entry` fixture.

/// One host entry row.
pub fn Fn(
	Host: &str,

	From: &str,

	To: &str,

	Mode: &str,
) -> LibraryStore::Interface::Host::Declaration::Entry::Type {
	LibraryStore::Interface::Host::Declaration::Entry::Type {
		From: String::from(From),

		Host: String::from(Host),

		Mode: String::from(Mode),

		To: String::from(To),
	}
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
