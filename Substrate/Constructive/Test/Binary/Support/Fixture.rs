//! # Constructive::Test::Binary::Support::Fixture: A scratch workspace root, removed when the test ends.

use std::path::PathBuf;

pub struct Struct {
	pub Root:PathBuf,
}

pub mod ImplDrop;
pub mod New;
pub mod Put;
