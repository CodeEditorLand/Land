//! # LibraryStore::Test::Selection::a_required_and_forbidden_capability_is_refused_as_unsatisfiable: a required and forbidden capability is refused as unsatisfiable
//!
//! ## Contract
//!
//! - `Fn` pins the `a_required_and_forbidden_capability_is_refused_as_unsatisfiable` case as authored.

#[test]
fn Fn() {
	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Contract::Selection::Derive::Fn(
		&Wanted("Desktop", &["Window"], &["Window"]),
		&Compositions,
		&Capabilities,
	)
	.expect_err("no composition both provides and forbids Window");

	assert!(
		Error.contains("Window"),
		"error names the unsatisfiable requirement: {Error}"
	);

	assert!(
		Error.contains("Desktop+Sky") && Error.contains("Headless"),
		"error lists the compositions tried: {Error}"
	);
}

use crate::Support::Contract::Selection::Wanted::Fn as Wanted;
use crate::Support::Contract::Selection::Row::Fn as Row;
