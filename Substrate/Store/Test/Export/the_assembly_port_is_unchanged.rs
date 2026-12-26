//! # LibraryStore::Test::Export::the_assembly_port_is_unchanged: the assembly port is unchanged
//!
//! ## Contract
//!
//! - `Fn` pins the `the_assembly_port_is_unchanged` case as authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Assembly")
		.expect("the assembly port is still declared");

	assert_eq!(
		Port.Hooks,

		vec![
			String::from("begin"),

			String::from("derive"),

			String::from("gate"),

			String::from("measure"),

			String::from("apply"),

			String::from("settle"),

			String::from("retire"),
		],

		"the assembly port keeps its seven hooks"
	);

	assert_eq!(Port.Lifecycle, "Procedure/Assembly");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
