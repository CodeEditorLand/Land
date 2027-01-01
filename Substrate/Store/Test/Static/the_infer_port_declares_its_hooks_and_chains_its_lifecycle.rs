//! # LibraryStore::Test::Static::the_infer_port_declares_its_hooks_and_chains_its_lifecycle: the infer port declares its hooks and chains its lifecycle
//!
//! ## Contract
//!
//! - `Fn` pins the `the_infer_port_declares_its_hooks_and_chains_its_lifecycle`
//!   case as authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Infer")
		.expect("the infer port is declared");

	assert_eq!(
		Port.Hooks,

		vec![
			String::from("scan"),

			String::from("parse"),

			String::from("extract"),

			String::from("lower"),

			String::from("project"),

			String::from("verify"),

			String::from("settle"),

			String::from("retire"),
		],

		"the infer port has its eight hooks"
	);

	assert_eq!(Port.Lifecycle, "Procedure/Infer");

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
		"scan", "parse", "extract", "lower", "project", "verify", "settle",

		"scan",
	] {
		State = Step(&State, Hook);

		assert!(!State.is_empty(), "no transition for `{Hook}`");
	}

	assert_eq!(State, "Scan", "settle loops back to scan");

	for Source in [
		"Idle", "Scan", "Parse", "Extract", "Lower", "Project", "Verify",

		"Settle",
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

	assert_eq!(
		LibraryStore::Workflow::Port::Defaults()
			.into_iter()
			.find(|Each| Each.ID == "Procedure/Assembly")
			.expect("the assembly port is still declared")
			.Hooks,

		vec![
			String::from("begin"),

			String::from("derive"),

			String::from("gate"),

			String::from("measure"),

			String::from("apply"),

			String::from("settle"),

			String::from("retire"),
		],

		"the assembly port keeps its hooks"
	);

	assert_eq!(
		LibraryStore::Workflow::Port::Defaults()
			.into_iter()
			.find(|Each| Each.ID == "Procedure/Export")
			.expect("the export port is still declared")
			.Hooks,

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

		"the export port keeps its hooks"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
