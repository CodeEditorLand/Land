//! # Constructive::Test::Binary::Support::Fixture: A scratch workspace root, removed when the test ends.

use std::path::PathBuf;

pub struct Struct {
	pub Root:PathBuf,
}

#[path = "Fixture/ImplDrop.rs"]
pub mod ImplDrop;
#[path = "Fixture/New.rs"]
pub mod New;
#[path = "Fixture/Put.rs"]
pub mod Put;
