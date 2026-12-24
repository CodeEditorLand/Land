//! # LibraryStore::Test::Export::settle_refuses_a_refused_step_by_name: settle refuses a refused step by name
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_a_refused_step_by_name` case as authored.

#[test]
fn Fn() {
	let Refused:Vec<LibraryStore::Workflow::Step::Type> = Ran()
		.into_iter()
		.map(|Each| {
			if Each.ID == "Procedure/Export/compile" {
				LibraryStore::Workflow::Step::Type {
					Outcome:String::from("Refused"),
					..Each
				}
			} else {
				Each
			}
		})
		.collect();

	let Fault = LibraryStore::Workflow::Procedure::Settle::Fn(&Refused, "debug-mountain-abc")
		.unwrap_err();

	assert!(
		Fault.contains("Procedure/Export/compile") && Fault.contains("Refused"),
		"the refusal must name the step and outcome, got: {Fault}"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
use crate::Support::Interface::Export::Ran::Fn as Ran;
