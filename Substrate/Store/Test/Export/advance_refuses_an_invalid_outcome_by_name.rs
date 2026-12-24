//! # LibraryStore::Test::Export::advance_refuses_an_invalid_outcome_by_name: advance refuses an invalid outcome by name
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_refuses_an_invalid_outcome_by_name` case as authored.

#[test]
fn Fn() {
	let Steps = Planned();

	let Fault = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "derive", "Bogus", "digest-1", "cmd", "gate", "r1",
	)
	.unwrap_err();

	assert!(
		Fault.contains("Bogus"),
		"the refusal must name the outcome, got: {Fault}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Planned::Fn as Planned;
