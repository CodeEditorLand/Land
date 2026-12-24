//! # LibraryStore::Test::Surface::Missing_Fields_Are_Refused: Missing Fields Are Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Missing_Fields_Are_Refused` case as authored.

#[test]
fn Fn() {
	for Clear in [0usize, 1, 2, 3, 4] {
		let mut Each = Row();

		match Clear {
			0 => Each.ID.clear(),

			1 => Each.Plane.clear(),

			2 => Each.Mechanism.clear(),

			3 => Each.Key.clear(),

			_ => Each.Source.clear(),
		}

		assert!(Surface::Validate(Path::new(""), &Each).is_err());
	}
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Surface::Row::Fn as Row;
