//! # LibraryStore::Test::ExportFamily::A_Bad_Row_Is_Refused: A Bad Row Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Bad_Row_Is_Refused` case as authored.

use std::path::Path;
use LibraryStore::Interface::Export;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::ExportFamily::Row::Fn as Row;

#[test]
fn Fn() {
	let mut Each = Row();

	Each.Operation = String::new();

	assert!(Export::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.ID = String::from("Water/transform");

	assert!(Export::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Requires.push(String::from("filesystem"));

	Each.Digest = Export::Digest_For::Fn(&Each);

	assert!(Export::Validate(Path::new(""), &Each).is_err());
}
