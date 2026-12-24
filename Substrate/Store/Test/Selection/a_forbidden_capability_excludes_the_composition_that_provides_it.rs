//! # LibraryStore::Test::Selection::a_forbidden_capability_excludes_the_composition_that_provides_it: a forbidden capability excludes the composition that provides it
//!
//! ## Contract
//!
//! - `Fn` pins the `a_forbidden_capability_excludes_the_composition_that_provides_it` case as authored.

#[test]
fn Fn() {
	let (Compositions, Capabilities) = Row();

	let Selection = LibraryStore::Contract::Selection::Derive::Fn(
		&Wanted("Server", &["DocumentService"], &["Window"]),
		&Compositions,
		&Capabilities,
	)
	.expect("Headless provides DocumentService by root closure");

	assert_eq!(Selection.ID, "Active");

	assert_eq!(Selection.Composition, "Headless");

	assert_eq!(Selection.Host, "Server");
}

use crate::Support::Contract::Selection::Composition::Fn as Composition;
use crate::Support::Contract::Selection::Wanted::Fn as Wanted;
use crate::Support::Contract::Selection::Row::Fn as Row;
