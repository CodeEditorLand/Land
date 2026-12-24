//! # LibraryStore::Test::Export::advance_moves_ran_to_settled: advance moves ran to settled
//!
//! ## Contract
//!
//! - `Fn` pins the `advance_moves_ran_to_settled` case as authored.

#[test]
fn Fn() {
	let Steps = Planned();

	let Ran = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Steps, "settle", "Ran", "digest-1", "cmd", "gate", "r1",
	)
	.expect("moves settle to Ran");

	let Settled = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Ran, "settle", "Settled", "digest-2", "cmd2", "gate2", "r2",
	)
	.expect("moves settle to Settled");

	let Step = Settled
		.iter()
		.find(|Each| Each.ID == "Procedure/Export/settle")
		.expect("the settle step survives");

	assert_eq!(Step.Outcome, "Settled");

	assert_eq!(Step.Digest, "digest-2");

	assert_eq!(Step.Receipt, "r2");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
use crate::Support::Interface::Export::Planned::Fn as Planned;
use crate::Support::Interface::Export::Settled::Fn as Settled;
use crate::Support::Interface::Export::Ran::Fn as Ran;
