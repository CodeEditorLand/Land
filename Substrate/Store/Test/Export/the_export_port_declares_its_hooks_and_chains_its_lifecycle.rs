//! # LibraryStore::Test::Export::the_export_port_declares_its_hooks_and_chains_its_lifecycle: the export port declares its hooks and chains its lifecycle
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `the_export_port_declares_its_hooks_and_chains_its_lifecycle` case as
//!   authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	assert_eq!(
		Port.Hooks,

		vec![
			String::from("resolve"),

			String::from("derive"),

			String::from("compile"),

			String::from("stage"),

			String::from("build"),

			String::from("package"),

			String::from("verify"),

			String::from("settle"),

			String::from("retire"),
		],

		"the export port has its nine hooks"
	);

	assert_eq!(Port.Lifecycle, "Procedure/Export");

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

	for Hook in [
		"resolve", "derive", "compile", "stage", "build", "package", "verify",

		"settle", "resolve",
	] {
		State = Step(&State, Hook);

		assert!(!State.is_empty(), "no transition for `{Hook}`");
	}

	assert_eq!(State, "Resolve", "settle loops back to resolve");

	for Source in [
		"Idle", "Resolve", "Derive", "Compile", "Stage", "Build", "Package",

		"Verify", "Settle",
	] {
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

use crate::Support::{
	Interface::Export::Step::Fn as Step,
	Shared::Fixture::Struct as Fixture,
};
