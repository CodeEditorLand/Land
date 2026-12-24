//! # LibraryStore::Test::Transition::next_matches_surface_or_wildcard_and_refuses_absent_edges: next matches surface or wildcard and refuses absent edges
//!
//! ## Contract
//!
//! - `Fn` pins the `next_matches_surface_or_wildcard_and_refuses_absent_edges` case as authored.

use LibraryStore::Lifecycle::Event;
use LibraryStore::Lifecycle::StateFamily;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let mut Row = Transition::Type {
		Derivation:String::from("test"),

		Digest:String::new(),

		Event:String::from("Fail"),

		From:String::from("Native"),

		Guard:String::new(),

		ID:String::from("Native-to-Emulated"),

		Surface:String::from("*"),

		To:String::from("Emulated"),
	};

	Row.Digest = Transition::Digest_For::Fn(&Row);

	let Rows = vec![Row];

	let Found = Transition::Next::Fn(&Rows, "api", "Native", "Fail")
		.expect("wildcard surface matches");

	assert_eq!(Found.To, "Emulated");

	assert!(Transition::Next::Fn(&Rows, "api", "Native", "Nope").is_none());

	assert!(Transition::Next::Fn(&Rows, "api", "Emulated", "Fail").is_none());
}
