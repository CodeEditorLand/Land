//! # LibraryStore::Test::Selection::a_capability_provided_twice_is_refused_as_ambiguous: a capability provided twice is refused as ambiguous
//!
//! ## Contract
//!
//! - `Fn` pins the `a_capability_provided_twice_is_refused_as_ambiguous` case as authored.

use crate::Support::Contract::Selection::Wanted::Fn as Wanted;
use crate::Support::Contract::Selection::Row::Fn as Row;

#[test]
fn Fn() {
	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Contract::Selection::Derive::Fn(
		&Wanted("Server", &["DocumentService"], &[]),
		&Compositions,
		&Capabilities,
	)
	.expect_err("both compositions provide DocumentService");

	assert!(Error.contains("ambiguous"), "error names the ambiguity: {Error}");

	assert!(Error.contains("Desktop+Sky"), "error names Desktop+Sky: {Error}");

	assert!(Error.contains("Headless"), "error names Headless: {Error}");
}
