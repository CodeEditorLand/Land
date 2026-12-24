//! # LibraryStore::Test::Surface::Unknown_Plane_And_Mechanism_Are_Refused: Unknown Plane And Mechanism Are Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Unknown_Plane_And_Mechanism_Are_Refused` case as authored.

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Surface::Row::Fn as Row;

#[test]
fn Fn() {
	let mut Each = Row();

	Each.Plane = String::from("Nowhere");

	Each.ID =
		Surface::Id_Of::Fn("Nowhere", "channel-registration", "statusbar", "");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Mechanism = String::from("telepathy");

	Each.ID = Surface::Id_Of::Fn("RendererMain", "telepathy", "statusbar", "");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());
}
