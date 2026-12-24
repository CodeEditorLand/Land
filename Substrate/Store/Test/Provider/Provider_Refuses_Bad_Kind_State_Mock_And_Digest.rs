//! # LibraryStore::Test::Provider::Provider_Refuses_Bad_Kind_State_Mock_And_Digest: Provider Refuses Bad Kind State Mock And Digest
//!
//! ## Contract
//!
//! - `Fn` pins the `Provider_Refuses_Bad_Kind_State_Mock_And_Digest` case as authored.

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Provider::Native::Fn as Native;

#[test]
fn Fn() {
	let mut Each = Native();

	Each.Kind = String::from("Magic");

	Each.Digest = Provider::Digest_For::Fn(&Each);

	assert!(Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Native();

	Each.State = String::from("Gone");

	Each.Digest = Provider::Digest_For::Fn(&Each);

	assert!(Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Native();

	Each.Kind = String::from("Emulated");

	Each.Mock = String::new();

	Each.Digest = Provider::Digest_For::Fn(&Each);

	assert!(
		Provider::Validate(Path::new(""), &Each).is_err(),
		"an Emulated provider needs a mock"
	);

	let mut Each = Native();

	Each.Digest = String::from("0000");

	assert!(Provider::Validate(Path::new(""), &Each).is_err());
}
