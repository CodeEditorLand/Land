//! # LibraryStore::Test::Export::plan_refuses_an_empty_profile_and_a_retire_only_port: plan refuses an empty profile and a retire only port
//!
//! ## Contract
//!
//! - `Fn` pins the `plan_refuses_an_empty_profile_and_a_retire_only_port` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;

#[test]
fn Fn() {
	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	let Fault =
		LibraryStore::Workflow::Procedure::Plan::Fn(&Port, "", "input-abc").unwrap_err();

	assert_eq!(Fault, "a procedure plan needs a profile");

	let Retire_Only = LibraryStore::Workflow::Port::Type {
		Hooks:vec![String::from("retire")],

		ID:String::from("Procedure/Retire"),

		..Port.clone()
	};

	let Fault = LibraryStore::Workflow::Procedure::Plan::Fn(
		&Retire_Only,
		"debug-mountain",
		"input-abc",
	)
	.unwrap_err();

	assert_eq!(Fault, "port `Procedure/Retire` declares no steps");
}
