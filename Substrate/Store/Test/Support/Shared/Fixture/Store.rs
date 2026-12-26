//! # LibraryStore::Test::Support::Shared::Fixture::Store: the fixture store path
//!
//! ## Contract
//!
//! - `Store` returns `<Root>/Knowledge.redb`.

impl Struct {

	/// The path of the fixture's `Knowledge.redb` store (not created until
	/// opened).
	pub fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

use std::path::PathBuf;

use super::Struct;
