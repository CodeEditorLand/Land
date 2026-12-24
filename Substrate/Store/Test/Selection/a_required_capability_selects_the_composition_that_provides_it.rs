//! # LibraryStore::Test::Selection::a_required_capability_selects_the_composition_that_provides_it: a required capability selects the composition that provides it
//!
//! ## Contract
//!
//! - `Fn` pins the `a_required_capability_selects_the_composition_that_provides_it` case as authored.

#[test]
fn Fn() {
	let (Compositions, Capabilities) = Row();

	let Selection = LibraryStore::Contract::Selection::Derive::Fn(
		&Wanted("Desktop", &["Window"], &[]),
		&Compositions,
		&Capabilities,
	)
	.expect("Desktop+Sky provides Window");

	assert_eq!(Selection.ID, "Active");

	assert_eq!(Selection.Composition, "Desktop+Sky");

	assert_eq!(Selection.Host, "Desktop");
}

use crate::Support::Contract::Selection::Composition::Fn as Composition;
use crate::Support::Contract::Selection::Wanted::Fn as Wanted;
use crate::Support::Contract::Selection::Row::Fn as Row;
