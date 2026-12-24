//! # LibraryStore::Test::Selection::an_unknown_required_capability_is_refused_by_name: an unknown required capability is refused by name
//!
//! ## Contract
//!
//! - `Fn` pins the `an_unknown_required_capability_is_refused_by_name` case as authored.

use crate::Support::Contract::Selection::Wanted::Fn as Wanted;
use crate::Support::Contract::Selection::Row::Fn as Row;

#[test]
fn Fn() {
	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Contract::Selection::Derive::Fn(
		&Wanted("Desktop", &["MissingCapability"], &[]),
		&Compositions,
		&Capabilities,
	)
	.expect_err("no composition provides MissingCapability");

	assert!(
		Error.contains("MissingCapability"),
		"error names the missing capability: {Error}"
	);

	assert!(
		Error.contains("Desktop+Sky") && Error.contains("Headless"),
		"error lists the compositions tried: {Error}"
	);
}
