//! # LibraryStore::Test::Static::admission_requires_provenance: admission requires provenance
//!
//! ## Contract
//!
//! - `Fn` pins the `admission_requires_provenance` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("admit");

	let Store = Fixture.Store();

	let Evidence = vec![String::from("review")];

	LibraryStore::Knowledge::Candidate::Propose::Fn(
		&Store,
		"c1",
		"registerFoo",
		"FactKind",
		"mined",
		&Evidence,
		"Rest-facts",
	)
	.expect("proposes");

	assert!(
		LibraryStore::Knowledge::Candidate::Admit::Fn(&Store, "c1", "", "in", "out").is_err(),
		"an admission without a tool is refused"
	);

	assert!(
		LibraryStore::Knowledge::Candidate::Admit::Fn(&Store, "c1", "review", "", "out")
			.is_err(),
		"an admission without an input digest is refused"
	);

	let Admitted =
		LibraryStore::Knowledge::Candidate::Admit::Fn(&Store, "c1", "review", "in", "out")
			.expect("admits");

	assert_eq!(Admitted.Status, "Admitted");

	assert_eq!(Admitted.Tool, "review");

	assert_eq!(Admitted.Input, "in");

	assert_eq!(Admitted.Output, "out");

	let Admitted_Only =
		LibraryStore::Knowledge::Candidate::Admitted::Fn(&Store).expect("admitted view");

	assert_eq!(Admitted_Only.len(), 1, "the admitted view lists it");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
