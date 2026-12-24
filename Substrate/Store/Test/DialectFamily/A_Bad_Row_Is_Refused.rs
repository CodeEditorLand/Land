//! # LibraryStore::Test::DialectFamily::A_Bad_Row_Is_Refused: A Bad Row Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Bad_Row_Is_Refused` case as authored.

use std::path::Path;
use LibraryStore::Interface::Dialect;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::DialectFamily::Row::Fn as Row;

#[test]
fn Fn() {
	let mut Each = Row();

	Each.Name = String::from("rest");

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Operations.clear();

	Each.Digest = Dialect::Digest_For::Fn(&Each);

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());

	let mut Each = Row();

	Each.Operations.push(String::from("material"));

	Each.Digest = Dialect::Digest_For::Fn(&Each);

	assert!(Dialect::Validate(Path::new(""), &Each).is_err());
}
