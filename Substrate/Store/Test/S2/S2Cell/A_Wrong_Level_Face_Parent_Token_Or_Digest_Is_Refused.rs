//! # LibraryStore::Test::S2Cell::A_Wrong_Level_Face_Parent_Token_Or_Digest_Is_Refused: A Wrong Level Face Parent Token Or Digest Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Wrong_Level_Face_Parent_Token_Or_Digest_Is_Refused` case
//!   as authored.

#[test]
fn Fn() {

	let mut Each = S2::Family::Cell::Defaults().remove(0);

	Each.Level = 3;

	assert!(S2::Family::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Cell::Defaults().remove(0);

	Each.Face = 4;

	assert!(S2::Family::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Cell::Defaults().remove(0);

	Each.Parent = String::from("1000000000000000");

	assert!(S2::Family::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Cell::Defaults().remove(0);

	Each.Token = String::from("wrong");

	assert!(S2::Family::Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Cell::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2::Family::Cell::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
