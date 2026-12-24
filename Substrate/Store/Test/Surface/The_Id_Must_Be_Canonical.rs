//! # LibraryStore::Test::Surface::The_Id_Must_Be_Canonical: The Id Must Be Canonical
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Id_Must_Be_Canonical` case as authored.

#[test]
fn Fn() {
	let mut Each = Row();

	Each.ID = String::from("RendererMain/channel-registration/other");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Method = String::from("set");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	Each.ID = Surface::Id_Of::Fn(
		"RendererMain",
		"channel-registration",
		"statusbar",
		"set",
	);

	assert!(Surface::Validate(Path::new(""), &Each).is_ok());
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Surface::Row::Fn as Row;
