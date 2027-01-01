//! # LibraryStore::Test::Static::the_substitute_port_declares_its_hooks_and_chains_its_lifecycle: the substitute port declares its hooks and chains its lifecycle
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `the_substitute_port_declares_its_hooks_and_chains_its_lifecycle` case as
//!   authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Substitute")
		.expect("the substitute port is declared");

	assert_eq!(
		Port.Hooks,

		vec![
			String::from("resolve"),

			String::from("contract"),

			String::from("lower"),

			String::from("wire"),

			String::from("verify"),

			String::from("settle"),

			String::from("retire"),
		],

		"the substitute port has its seven hooks"
	);

	assert_eq!(Port.Lifecycle, "Procedure/Substitute");

	let Machine = LibraryStore::Workflow::Port::Lifecycle::Fn(&Port);

	assert!(!Machine.is_empty(), "the port derives a lifecycle machine");

	let Step = |From:&str, Event:&str| -> String {
		Machine
			.iter()
			.find(|Each| Each.From == From && Each.Event == Event)
			.map(|Each| Each.To.clone())
			.unwrap_or_default()
	};

	let mut State = String::from("Idle");

	for Hook in
		["resolve", "contract", "lower", "wire", "verify", "settle", "resolve"]
	{
		State = Step(&State, Hook);

		assert!(!State.is_empty(), "no transition for `{Hook}`");
	}

	assert_eq!(State, "Resolve", "settle loops back to resolve");

	for Source in
		["Idle", "Resolve", "Contract", "Lower", "Wire", "Verify", "Settle"]
	{
		assert_eq!(
			Step(Source, "retire"),

			"Retired",

			"retire is terminal from `{Source}`"
		);
	}

	for Each in &Machine {
		assert!(
			Port.Hooks.contains(&Each.Event),

			"machine event `{}` is not a port hook",

			Each.Event
		);
	}
}

use crate::Support::Shared::Fixture::Struct as Fixture;
