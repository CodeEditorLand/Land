//! # LibraryStore::Test::Export::advance_refuses_a_step_that_is_not_pending: advance refuses a step that is not pending
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_refuses_a_step_that_is_not_pending` case as authored.

#[test]
fn Fn() {
	let Steps = Planned();

	let Ran = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "derive", "Ran", "digest-1", "cmd", "gate", "r1",
	)
	.expect("moves derive to Ran");

	let Fault = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Ran, "derive", "Ran", "digest-2", "cmd2", "gate2", "r2",
	)
	.unwrap_err();

	assert!(
		Fault.contains("Procedure/Export/derive") && Fault.contains("Ran"),
		"the refusal must name the step and outcomes, got: {Fault}"
	);

	let Pending_Settled = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "compile", "Settled", "digest-1", "cmd", "gate", "r1",
	)
	.unwrap_err();

	assert!(
		Pending_Settled.contains("Procedure/Export/compile")
			&& Pending_Settled.contains("Pending")
			&& Pending_Settled.contains("Settled"),
		"a Pending step cannot jump to Settled, got: {Pending_Settled}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Planned::Fn as Planned;
use crate::Support::Interface::Export::Settled::Fn as Settled;
use crate::Support::Interface::Export::Ran::Fn as Ran;
