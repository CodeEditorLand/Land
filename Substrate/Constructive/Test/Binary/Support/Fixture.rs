//! # Constructive::Test::Binary::Support::Fixture: A scratch workspace root, removed when the test ends.

pub struct SupportFixtureRow {
	pub Root: PathBuf,
}

#[path = "Fixture/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "Fixture/New.rs"]
pub mod New;

#[path = "Fixture/Put.rs"]
pub mod Put;

use std::path::PathBuf;
