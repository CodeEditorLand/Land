//! # LibraryStore::Test::Support::Runtime::Junction::Init: create an empty fixture store
//!
//! ## Contract
//!
//! - `Init` creates the fixture's `Knowledge.redb` store file.

impl Fixture {

	/// Create an empty store: a consumer polls a store that exists, and an
	/// absent store is a different answer.
	pub fn Init(&self) {
		let _ = Tabular::Storage::Open::Access::Write::Fn(&self.Store())
			.expect("store");
	}
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;
