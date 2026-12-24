//! # LibraryStore::Test::Support::Runtime::Junction::Init: create an empty fixture store
//!
//! ## Contract
//!
//! - `Init` creates the fixture's `Knowledge.redb` store file.

use crate::Support::Shared::Fixture::Struct as Fixture;

impl Fixture {
	/// Create an empty store: a consumer polls a store that exists, and an
	/// absent store is a different answer.
	pub fn Init(&self) {
		let _ = Tabular::Open::Write(&self.Store()).expect("store");
	}
}
