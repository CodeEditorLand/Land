//! # LibraryStore::Test::Support::Shared::Fixture::ImplDrop: remove the fixture directory
//!
//! ## Contract
//!
//! - `Drop` removes the fixture directory tree.

impl Drop for SharedFixture {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

use super::SharedFixture;
