//! # LibraryStore::Test::Export::advance_moves_pending_to_ran_and_records_its_evidence: advance moves pending to ran and records its evidence
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_moves_pending_to_ran_and_records_its_evidence` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
use crate::Support::Interface::Export::Planned::Fn as Planned;
use crate::Support::Interface::Export::Ran::Fn as Ran;

#[test]
fn Fn() {
	let Steps = Planned();

	let Updated = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps,
		"derive",
		"Ran",
		"digest-1",
		"store export derive",
		"cargo test -p Store",
		"r1",
	)
	.expect("advances the derive step");

	assert_eq!(Updated.len(), Steps.len(), "the plan keeps its steps");

	let Step = Updated
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/derive")
		.expect("the derive step survives");

	assert_eq!(Step.Outcome, "Ran");

	assert_eq!(Step.Digest, "digest-1");

	assert_eq!(Step.Command, "store export derive");

	assert_eq!(Step.Gate, "cargo test -p Store");

	assert_eq!(Step.Receipt, "r1");

	for Each in &Updated {
		if Each.ID == "Procedure/Export/derive" {
			continue;
		}

		let Before = Steps
			.iter()
			.find(|One| One.ID == Each.ID)
			.expect("every step existed before");

		assert_eq!(Each, Before, "other steps are untouched");
	}
}
