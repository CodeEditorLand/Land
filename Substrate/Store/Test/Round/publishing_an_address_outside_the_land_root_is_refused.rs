//! # LibraryStore::Test::Round::publishing_an_address_outside_the_land_root_is_refused: publishing an address outside the land root is refused
//!
//! ## Contract
//!
//! - `Fn` pins the `publishing_an_address_outside_the_land_root_is_refused`
//!   case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("outside");

	let Beyond = Fixture::New("beyond");

	let Outside = Beyond.Root.clone();

	std::fs::write(Outside.join("one.js"), "alpha").expect("file");

	let Fault = LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),

		"Rest",

		"Tree",

		&Outside.display().to_string(),

		"Server",
	)
	.unwrap_err();

	assert!(
		Fault.contains("outside the Land root"),

		"expected a refusal naming the root, got: {Fault}"
	);
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::Shared::Fixture::Struct as Fixture;
