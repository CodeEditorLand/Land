//! # LibraryStore::Test::Export::settle_refuses_a_step_id_without_the_export_prefix: settle refuses a step id without the export prefix
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_a_step_id_without_the_export_prefix` case as
//!   authored.

#[test]
fn Fn() {

	let mut Steps = Ran();

	Steps[0].ID = String::from("derive");

	let Fault = LibraryStore::Workflow::Procedure::Settle::Fn(
		&Steps,

		"debug-mountain-abc",
	)
	.unwrap_err();

	assert!(
		Fault.contains("derive") && Fault.contains("has no hook id"),

		"the refusal must name the step, got: {Fault}"
	);
}

use crate::Support::{
	Interface::Export::Ran::Fn as Ran,
	Shared::Fixture::Struct as Fixture,
};
