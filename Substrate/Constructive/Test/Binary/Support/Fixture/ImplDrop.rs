//! # Constructive::Test::Binary::Support::Fixture::ImplDrop

impl Drop for super::Struct {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

use std::path::PathBuf;
