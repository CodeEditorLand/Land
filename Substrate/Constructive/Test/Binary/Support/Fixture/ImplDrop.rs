//! # Constructive::Test::Binary::Support::Fixture::ImplDrop: remove the fixture's scratch root when it drops

impl Drop for super::SupportFixtureRow {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

use std::path::PathBuf;
