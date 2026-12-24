//! # LibraryStore::Test::Export::settle_moves_all_eight_ran_steps_to_settled_with_the_receipt_id: settle moves all eight ran steps to settled with the receipt id
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_moves_all_eight_ran_steps_to_settled_with_the_receipt_id` case as authored.

#[test]
fn Fn() {
	let Steps = Ran();

	assert_eq!(Steps.len(), 8, "the plan has eight non-retire steps");

	assert!(
		Steps.iter().all(|Each| Each.Outcome == "Ran"),
		"every step is Ran before settling"
	);

	let Settled = LibraryStore::Workflow::Procedure::Settle::Fn(&Steps, "debug-mountain-abc")
		.expect("settles the ran plan");

	assert_eq!(Settled.len(), Steps.len(), "the plan keeps its steps");

	for Step in &Settled {
		assert_eq!(Step.Outcome, "Settled");

		assert_eq!(Step.Receipt, "debug-mountain-abc");

		let Hook = Step
			.ID
			.strip_prefix("Procedure/Export/")
			.expect("step has hook id");

		assert_eq!(Step.Digest, format!("d-{Hook}"));

		assert_eq!(Step.Command, format!("cmd-{Hook}"));

		assert_eq!(Step.Gate, format!("gate-{Hook}"));

		let Before = Steps
			.iter()
			.find(|One| One.ID == Step.ID)
			.expect("every step existed before");

		assert_eq!(Step.Profile, Before.Profile);

		assert_eq!(Step.Input, Before.Input);

		assert_eq!(Step.Digest, Before.Digest);

		assert_eq!(Step.Command, Before.Command);

		assert_eq!(Step.Gate, Before.Gate);
	}

	let Receipt = LibraryStore::Workflow::Procedure::Receipt::Fn(&Settled)
		.expect("derives the receipt");

	assert_eq!(
		Receipt.Output,
		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(&Settled),
		"the receipt output is the settled plan digest"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
use crate::Support::Interface::Export::Settled::Fn as Settled;
use crate::Support::Interface::Export::Ran::Fn as Ran;
