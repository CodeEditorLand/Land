//! # LibraryStore::Test::S2Stores::S2Shape_Refuses_Bad_Kind_Cell_And_Digest: S2Shape Refuses Bad Kind Cell And Digest
//!
//! ## Contract
//!
//! - `Fn` pins the `S2Shape_Refuses_Bad_Kind_Cell_And_Digest` case as authored.

#[test]
fn Fn() {

	let mut Each = S2::Family::Shape::Defaults().remove(0);

	Each.Kind = String::from("Macro");

	Each.Digest = S2::Family::Shape::Digest_For::Fn(&Each);

	assert!(S2::Family::Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Shape::Defaults().remove(0);

	Each.Region = String::from("not-a-cell");

	Each.Digest = S2::Family::Shape::Digest_For::Fn(&Each);

	assert!(S2::Family::Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Shape::Defaults().remove(0);

	Each.Path = String::from("1000000000000000>zz");

	Each.Digest = S2::Family::Shape::Digest_For::Fn(&Each);

	assert!(S2::Family::Shape::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Shape::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2::Family::Shape::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
