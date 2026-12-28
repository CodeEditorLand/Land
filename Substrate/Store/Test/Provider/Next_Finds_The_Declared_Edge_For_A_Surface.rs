//! # LibraryStore::Test::Provider::Next_Finds_The_Declared_Edge_For_A_Surface: Next Finds The Declared Edge For A Surface
//!
//! ## Contract
//!
//! - `Fn` pins the `Next_Finds_The_Declared_Edge_For_A_Surface` case as
//!   authored.

#[test]
fn Fn() {

	let Row = Transition::Defaults();

	assert_eq!(
		Transition::Next::Fn(
			&Row,

			"RendererMain/statusbar:set",

			"Emulated",

			"Handler_Exists",
		)
		.expect("the mock-to-native edge applies to every surface")
		.To,

		"Native"
	);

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

use LibraryStore::{Inventory::Provider, Lifecycle::Transition};

use crate::Support::{
	Inventory::Provider::Native::Fn as Native,
	Shared::Scratch::Fn as Scratch,
};
