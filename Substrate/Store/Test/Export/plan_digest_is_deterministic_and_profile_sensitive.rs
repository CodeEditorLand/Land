//! # LibraryStore::Test::Export::plan_digest_is_deterministic_and_profile_sensitive: plan digest is deterministic and profile sensitive
//!
//! ## Contract
//!
//! - `Fn` pins the `plan_digest_is_deterministic_and_profile_sensitive` case as
//!   authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	let First = LibraryStore::Workflow::Procedure::Plan::Fn(
		&Port,

		"debug-mountain",

		"input-abc",
	)
	.expect("plans the export steps");

	assert_eq!(
		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(&First),

		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(
			&LibraryStore::Workflow::Procedure::Plan::Fn(
				&Port,

				"debug-mountain",

				"input-abc"
			)
			.expect("plans the same steps again")
		),

		"the same plan has the same digest"
	);

	assert_ne!(
		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(&First),

		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(
			&LibraryStore::Workflow::Procedure::Plan::Fn(
				&Port,

				"web-browser",

				"input-abc"
			)
			.expect("plans another profile")
		),

		"a different profile has a different plan digest"
	);

	assert_eq!(
		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(&First).len(),

		64
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
