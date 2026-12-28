//! # LibraryStore::Test::Static::the_lifecycle_walks_the_assembly_hooks: the lifecycle walks the assembly hooks
//!
//! ## Contract
//!
//! - `Fn` pins the `the_lifecycle_walks_the_assembly_hooks` case as authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Assembly")
		.expect("the assembly port is declared");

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
		["begin", "derive", "gate", "measure", "apply", "settle", "begin"]
	{
		State = Step(&State, Hook);

		assert!(!State.is_empty(), "no transition for `{Hook}`");
	}

	assert_eq!(State, "Begin", "settle loops back to begin");

	assert_eq!(Step(&State, "retire"), "Retired", "retire is terminal");

	for Each in &Machine {
		assert!(
			Port.Hooks.contains(&Each.Event),

			"machine event `{}` is not a port hook",

			Each.Event
		);
	}
}

use crate::Support::Shared::Fixture::Struct as Fixture;
