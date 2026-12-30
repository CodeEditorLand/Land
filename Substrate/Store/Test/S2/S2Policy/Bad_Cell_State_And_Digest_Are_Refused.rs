//! # LibraryStore::Test::S2Policy::Bad_Cell_State_And_Digest_Are_Refused: Bad Cell State And Digest Are Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Bad_Cell_State_And_Digest_Are_Refused` case as authored.

#[test]
fn Fn() {

	let mut Each = S2::Family::Policy::Defaults().remove(0);

	Each.Cell = String::from("not-a-cell");

	Each.Digest = S2::Family::Policy::Digest_For::Fn(&Each);

	assert!(S2::Family::Policy::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Policy::Defaults().remove(0);

	Each.State = String::from("Maybe");

	Each.Digest = S2::Family::Policy::Digest_For::Fn(&Each);

	assert!(S2::Family::Policy::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Policy::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2::Family::Policy::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
