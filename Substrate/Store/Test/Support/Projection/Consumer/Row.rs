//! # LibraryStore::Test::Support::Projection::Consumer::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(
	Service: &str,

	Symbol: &str,

	Module: &str,

	Context: &str,
) -> LibraryStore::Projection::Consumer::Type {
	LibraryStore::Projection::Consumer::Type {
		Context: String::from(Context),

		Module: String::from(Module),

		Service: String::from(Service),

		Symbol: String::from(Symbol),
	}
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
