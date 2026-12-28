//! # LibraryStore::Test::Export::plan_refuses_an_empty_profile_and_a_retire_only_port: plan refuses an empty profile and a retire only port
//!
//! ## Contract
//!
//! - `Fn` pins the `plan_refuses_an_empty_profile_and_a_retire_only_port` case
//!   as authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	assert_eq!(
		LibraryStore::Workflow::Procedure::Plan::Fn(&Port, "", "input-abc")
			.unwrap_err(),

		"a procedure plan needs a profile"
	);

	assert_eq!(
		LibraryStore::Workflow::Procedure::Plan::Fn(
			&LibraryStore::Workflow::Port::Type {
				Hooks:vec![String::from("retire")],

				ID:String::from("Procedure/Retire"),

				..Port.clone()
			},

			"debug-mountain",

			"input-abc",
		)
		.unwrap_err(),

		"port `Procedure/Retire` declares no steps"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
