//! # LibraryStore::Test::Export::receipt_refuses_a_pending_or_ran_step_by_name: receipt refuses a pending or ran step by name
//!
//! ## Contract
//!
//! - `Fn` pins the `receipt_refuses_a_pending_or_ran_step_by_name` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
use crate::Support::Interface::Export::Planned::Fn as Planned;
use crate::Support::Interface::Export::Settled::Fn as Settled;
use crate::Support::Interface::Export::Ran::Fn as Ran;

#[test]
fn Fn() {
	let Pending = Planned();

	let Fault = LibraryStore::Workflow::Procedure::Receipt::Fn(&Pending).unwrap_err();

	assert_eq!(
		Fault,
		"step `Procedure/Export/resolve` is Pending: only a settled plan has \
		 a receipt"
	);

	let Ran = LibraryStore::Workflow::Procedure::Advance::Fn(
		&Pending, "derive", "Ran", "digest-1", "cmd", "gate", "r1",
	)
	.expect("moves derive to Ran");

	let Fault = LibraryStore::Workflow::Procedure::Receipt::Fn(&Ran).unwrap_err();

	assert_eq!(
		Fault,
		"step `Procedure/Export/resolve` is Pending: only a settled plan has \
		 a receipt"
	);

	let Ran_Only:Vec<LibraryStore::Workflow::Step::Type> = Settled()
		.into_iter()
		.map(|Each| {
			if Each.ID == "Procedure/Export/derive" {
				LibraryStore::Workflow::Step::Type { Outcome:String::from("Ran"), ..Each }
			} else {
				Each
			}
		})
		.collect();

	let Fault = LibraryStore::Workflow::Procedure::Receipt::Fn(&Ran_Only).unwrap_err();

	assert_eq!(
		Fault,
		"step `Procedure/Export/derive` is Ran: only a settled plan has a \
		 receipt"
	);
}
