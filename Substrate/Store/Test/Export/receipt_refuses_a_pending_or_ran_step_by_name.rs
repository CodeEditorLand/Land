//! # LibraryStore::Test::Export::receipt_refuses_a_pending_or_ran_step_by_name: receipt refuses a pending or ran step by name
//!
//! ## Contract
//!
//! - `Fn` pins the `receipt_refuses_a_pending_or_ran_step_by_name` case as
//!   authored.

#[test]
fn Fn() {

	let Pending = Planned();

	assert_eq!(
		LibraryStore::Workflow::Procedure::Receipt::Fn(&Pending).unwrap_err(),

		"step `Procedure/Export/resolve` is Pending: only a settled plan has \
		 a receipt"
	);

	assert_eq!(
		LibraryStore::Workflow::Procedure::Receipt::Fn(
			&LibraryStore::Workflow::Procedure::Advance::Fn(
				&Pending, "derive", "Ran", "digest-1", "cmd", "gate", "r1",
			)
			.expect("moves derive to Ran")
		)
		.unwrap_err(),

		"step `Procedure/Export/resolve` is Pending: only a settled plan has \
		 a receipt"
	);

	let Ran_Only:Vec<LibraryStore::Workflow::Step::Type> = Settled()
		.into_iter()
		.map(|Each| {
			if Each.ID == "Procedure/Export/derive" {
				LibraryStore::Workflow::Step::Type {
					Outcome:String::from("Ran"),
					..Each
				}
			} else {
				Each
			}
		})
		.collect();

	assert_eq!(
		LibraryStore::Workflow::Procedure::Receipt::Fn(&Ran_Only).unwrap_err(),

		"step `Procedure/Export/derive` is Ran: only a settled plan has a \
		 receipt"
	);
}

use crate::Support::{
	Interface::Export::{
		Planned::Fn as Planned,
		Ran::Fn as Ran,
		Settled::Fn as Settled,
		Step::Fn as Step,
	},
	Shared::Fixture::Struct as Fixture,
};
