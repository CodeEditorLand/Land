//! # LibraryStore::Test::Export::advance_refuses_an_empty_digest_on_ran_or_settled: advance refuses an empty digest on ran or settled
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_refuses_an_empty_digest_on_ran_or_settled` case as
//!   authored.

#[test]
fn Fn() {

	let Steps = Planned();

	let Fault = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "derive", "Ran", "", "cmd", "gate", "r1",
	)
	.unwrap_err();

	assert!(
		Fault.contains("Procedure/Export/derive")
			&& Fault.contains("needs a digest"),

		"the refusal must name the step and the digest, got: {Fault}"
	);

	let Ran = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "derive", "Ran", "digest-1", "cmd", "gate", "r1",
	)
	.expect("moves derive to Ran");

	let Fault = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Ran, "derive", "Settled", "", "cmd", "gate", "r2",
	)
	.unwrap_err();

	assert!(
		Fault.contains("Procedure/Export/derive")
			&& Fault.contains("needs a digest"),

		"a Settled step also needs a digest, got: {Fault}"
	);
}

use crate::Support::{
	Interface::Export::{
		Planned::Fn as Planned,
		Ran::Fn as Ran,
		Settled::Fn as Settled,
	},
	Shared::Fixture::Struct as Fixture,
};
