//! # LibraryStore::Test::Surface::Provider_And_Status_Are_Checked: Provider And Status Are Checked
//!
//! ## Contract
//!
//! - `Fn` pins the `Provider_And_Status_Are_Checked` case as authored.

#[test]
fn Fn() {
	let mut Each = Row();

	Each.Provider = String::from("Magic");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Provider = String::from("Unknown");

	Each.Status = String::from("Derived");

	assert!(
		Surface::Validate(Path::new(""), &Each).is_ok(),
		"a Derived surface may not know its provider yet"
	);

	Each.Status = String::from("Declared");

	assert!(
		Surface::Validate(Path::new(""), &Each).is_err(),
		"a Declared surface must name a provider"
	);

	let mut Each = Row();

	Each.Status = String::from("Hole");

	Each.Provider = String::from("Unknown");

	assert!(
		Surface::Validate(Path::new(""), &Each).is_ok(),
		"a Hole may have no provider yet"
	);

	let mut Each = Row();

	Each.Status = String::from("Maybe");

	assert!(Surface::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Surface::Row::Fn as Row;
