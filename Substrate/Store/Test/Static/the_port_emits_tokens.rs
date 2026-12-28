//! # LibraryStore::Test::Static::the_port_emits_tokens: the port emits tokens
//!
//! ## Contract
//!
//! - `Fn` pins the `the_port_emits_tokens` case as authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Assembly")
		.expect("the assembly port");

	let Text = LibraryStore::Build::Emit::Port::Fn(&Port)
		.expect("emits the port tokens");

	for Expected in [
		"pub const PORT",

		"Procedure/Assembly",

		"pub const LIFECYCLE",

		"pub const HOOKS",

		"pub const TRANSITION",

		"hook:retire",

		"Retired",
	] {
		assert!(Text.contains(Expected), "missing `{Expected}` in:\n{Text}");
	}
}

use crate::Support::Shared::Fixture::Struct as Fixture;
