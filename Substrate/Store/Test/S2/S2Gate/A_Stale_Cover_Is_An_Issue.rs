//! # LibraryStore::Test::S2Gate::A_Stale_Cover_Is_An_Issue: A Stale Cover Is An Issue
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Stale_Cover_Is_An_Issue` case as authored.

#[test]
fn Fn() {

	let mut Flow = S2::Family::Flow::Defaults().remove(0);

	Flow.Region = String::new();

	let Issues = S2::Address::Gate::Check::Fn(
		&S2::Family::Shape::Defaults(),

		&S2::Family::Invocation::Defaults(),

		&S2::Family::Sequence::Defaults(),

		&[Flow],

		&S2::Family::Policy::Defaults(),
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("cover disagrees")),

		"a stale flow cover is an issue: {Issues:?}"
	);
}

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
