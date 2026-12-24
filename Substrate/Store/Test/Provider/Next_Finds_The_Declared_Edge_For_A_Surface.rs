//! # LibraryStore::Test::Provider::Next_Finds_The_Declared_Edge_For_A_Surface: Next Finds The Declared Edge For A Surface
//!
//! ## Contract
//!
//! - `Fn` pins the `Next_Finds_The_Declared_Edge_For_A_Surface` case as authored.

#[test]
fn Fn() {
	let Row = Transition::Defaults();

	let Found = Transition::Next::Fn(
		&Row,
		"RendererMain/statusbar:set",
		"Emulated",
		"Handler_Exists",
	)
	.expect("the mock-to-native edge applies to every surface");

	assert_eq!(Found.To, "Native");

	assert!(
		Transition::Next::Fn(
			&Row,
			"RendererMain/statusbar:set",
			"Native",
			"Handler_Exists"
		)
		.is_none(),
		"a native provider has no native-to-native edge"
	);
}

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::Provider::Native::Fn as Native;
