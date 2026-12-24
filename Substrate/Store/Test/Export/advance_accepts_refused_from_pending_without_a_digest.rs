//! # LibraryStore::Test::Export::advance_accepts_refused_from_pending_without_a_digest: advance accepts refused from pending without a digest
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_accepts_refused_from_pending_without_a_digest` case as authored.

#[test]
fn Fn() {
	let Steps = Planned();

	let Refused = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "compile", "Refused", "", "cmd", "gate", "r1",
	)
	.expect("a refused step needs no digest");

	let Step = Refused
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/compile")
		.expect("the compile step survives");

	assert_eq!(Step.Outcome, "Refused");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
use crate::Support::Interface::Export::Planned::Fn as Planned;
