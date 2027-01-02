//! # Constructive::Test::Binary::Support::Fixture::ImplDrop: impl drop

impl Drop for super::SupportFixtureRow {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

use std::path::PathBuf;
