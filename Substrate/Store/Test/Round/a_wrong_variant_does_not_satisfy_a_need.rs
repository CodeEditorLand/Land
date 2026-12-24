//! # LibraryStore::Test::Round::a_wrong_variant_does_not_satisfy_a_need: a wrong variant does not satisfy a need
//!
//! ## Contract
//!
//! - `Fn` pins the `a_wrong_variant_does_not_satisfy_a_need` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("variant");

	// The producer shipped a Static tree.
	LibraryStore::Runtime::Publish::Fn(
		&Fixture.Store(),
		"Rest",
		"Tree",
		&Fixture.Tree(),
		"Static",
	)
	.expect("publishes");

	// A consumer that asked for Server must not be satisfied by a Static
	// tree: a variant build must not consume another variant's tree.
	let Readiness = LibraryStore::Runtime::Poll::Fn(
		&Fixture.Store(),
		&[Need("Rest", "Tree", "Server")],
	)
	.expect("polls");

	assert!(
		!Readiness.Ready,
		"a Static tree must not satisfy a Server need: {Readiness:?}"
	);

	// And the refusal names the constraint, not just the kind.
	assert_eq!(
		Readiness.Waiting,
		vec![String::from("Rest/Tree (variant Server)")]
	);

	// The same artefact *does* satisfy an unconstrained need: an empty variant
	// means "any", which is how one tree can serve every flavour.
	let Loose =
		LibraryStore::Runtime::Poll::Fn(&Fixture.Store(), &[Need("Rest", "Tree", "")])
			.expect("polls");

	assert!(Loose.Ready);
}

use std::path::Path;
use redb::{ReadableDatabase, ReadableTable};
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Need::Fn as Need;
