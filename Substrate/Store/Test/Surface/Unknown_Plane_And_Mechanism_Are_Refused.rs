//! # LibraryStore::Test::Surface::Unknown_Plane_And_Mechanism_Are_Refused: Unknown Plane And Mechanism Are Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Unknown_Plane_And_Mechanism_Are_Refused` case as authored.

#[test]
fn Fn() {

	let mut Each = Row();

	Each.Plane = String::from("Nowhere");

	Each.ID =
		Surface::ID_Of::Fn("Nowhere", "channel-registration", "statusbar", "");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Mechanism = String::from("telepathy");

	Each.ID = Surface::ID_Of::Fn("RendererMain", "telepathy", "statusbar", "");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;

use LibraryStore::Inventory::{Mechanism, Surface};

use crate::Support::{
	Inventory::Surface::Row::Fn as Row,
	Shared::Scratch::Fn as Scratch,
};
