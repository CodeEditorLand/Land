//! # LibraryStore::Test::Export::advance_accepts_refused_from_pending_without_a_digest: advance accepts refused from pending without a digest
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_accepts_refused_from_pending_without_a_digest` case
//!   as authored.

#[test]
fn Fn() {

	assert_eq!(
		LibraryStore::Workflow::Procedure::Advance::Fn(
			&Planned(),

			"compile",

			"Refused",

			"",

			"cmd",

			"gate",

			"r1",
		)
		.expect("a refused step needs no digest")
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/compile")
		.expect("the compile step survives")
		.Outcome,

		"Refused"
	);
}

use crate::Support::{
	Interface::Export::{Planned::Fn as Planned, Step::Fn as Step},
	Shared::Fixture::Struct as Fixture,
};
