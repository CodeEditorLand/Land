//! # LibraryStore::Test::Provider::Transition_Refuses_Bad_Kinds_Self_Edge_And_Digest: Transition Refuses Bad Kinds Self Edge And Digest
//!
//! ## Contract
//!
//! - `Fn` pins the `Transition_Refuses_Bad_Kinds_Self_Edge_And_Digest` case as authored.

#[test]
fn Fn() {
	let mut Each = Transition::Defaults().remove(0);

	Each.To = String::from("Nowhere");

	Each.Digest = Transition::Digest_For::Fn(&Each);

	assert!(Transition::Validate(Path::new(""), &Each).is_err());

	let mut Each = Transition::Defaults().remove(0);

	Each.To = Each.From.clone();

	Each.Digest = Transition::Digest_For::Fn(&Each);

	assert!(Transition::Validate(Path::new(""), &Each).is_err());

	let mut Each = Transition::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(Transition::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
