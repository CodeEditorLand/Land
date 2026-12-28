//! # LibraryStore::Test::S2Gate::The_Default_S2_Rows_Are_Closed: The Default S2 Rows Are Closed
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Default_S2_Rows_Are_Closed` case as authored.

#[test]
fn Fn() {

	let Issues = S2::Address::Gate::Check::Fn(
		&S2::Family::Shape::Defaults(),

		&S2::Family::Invocation::Defaults(),

		&S2::Family::Sequence::Defaults(),

		&S2::Family::Flow::Defaults(),

		&S2::Family::Policy::Defaults(),
	);

	assert!(Issues.is_empty(), "defaults are closed: {Issues:?}");
}

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
