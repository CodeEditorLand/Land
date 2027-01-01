//! # LibraryStore::Test::Machine::A_Complete_Transition_Is_Accepted_And_A_Missing_Guard_Is_Refused: A Complete Transition Is Accepted And A Missing Guard Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `A_Complete_Transition_Is_Accepted_And_A_Missing_Guard_Is_Refused` case as
//!   authored.

#[test]
fn Fn() {

	let Each = Row("Document", "Clean", "Edit", "Dirty", "Change");

	assert!(Machine::Validate(Path::new(""), &Each).is_ok());

	let mut Bad = Each.clone();

	Bad.Guard.clear();

	let Fault = Machine::Validate(Path::new(""), &Bad)
		.expect_err("empty guard refuses");

	assert!(
		Fault.contains("Document:Clean:Edit") && Fault.contains("no guard"),

		"the refusal names the transition and the missing guard: {Fault}"
	);
}

use std::path::Path;

use LibraryStore::Lifecycle::Machine;

use crate::Support::{
	Lifecycle::Machine::Row::Fn as Row,
	Shared::Scratch::Fn as Scratch,
};
