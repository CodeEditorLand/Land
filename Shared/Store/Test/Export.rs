//! The export procedure: its port row, its derived lifecycle and its step
//! family.
//!
//! The port names the hooks the export procedure exposes, the lifecycle is
//! derived from those hooks, and the `Export` family stores one validated step
//! record per hook.

use std::path::PathBuf;

/// A scratch store, removed when the test ends.
struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("store-export-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}

	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// One valid step row.
fn Step() -> Store::Export::Type {
	Store::Export::Type {
		Id:String::from("export/derive"),

		Profile:String::from("Headless"),

		Input:String::from("tree"),

		Digest:String::from("abc123"),

		Command:String::from("store export"),

		Gate:String::from("cargo test -p Store"),

		Outcome:String::from("Ran"),

		Receipt:String::from("r1"),
	}
}

#[test]
fn the_export_port_declares_its_hooks_and_chains_its_lifecycle() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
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

	let Machine = Store::Port::Lifecycle(&Port);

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
		"resolve", "derive", "compile", "stage", "build", "package",
		"verify", "settle", "resolve",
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

#[test]
fn the_assembly_port_is_unchanged() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Assembly")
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

#[test]
fn an_export_step_round_trips_through_a_scratch_store() {
	let Fixture = Fixture::New("roundtrip");

	let Store = Fixture.Store();

	let Row = Step();

	Store::Export::Write(&Store, &[Row.clone()]).expect("writes the step");

	let Rows = Store::Export::Read(&Store).expect("reads the steps");

	assert_eq!(Rows, vec![Row]);
}

#[test]
fn an_export_step_refuses_an_empty_id_or_profile() {
	let Fixture = Fixture::New("identity");

	let Store = Fixture.Store();

	let No_Id = Store::Export::Type { Id:String::new(), ..Step() };

	assert!(
		Store::Export::Write(&Store, &[No_Id]).is_err(),
		"an empty id is refused at write"
	);

	let No_Profile =
		Store::Export::Type { Profile:String::new(), ..Step() };

	assert!(
		Store::Export::Write(&Store, &[No_Profile]).is_err(),
		"an empty profile is refused at write"
	);
}

#[test]
fn an_export_step_refuses_an_unknown_outcome_by_name() {
	let Fixture = Fixture::New("outcome");

	let Store = Fixture.Store();

	let Unknown = Store::Export::Type {
		Outcome:String::from("Bogus"),
		..Step()
	};

	let Fault = Store::Export::Write(&Store, &[Unknown]).unwrap_err();

	assert!(
		Fault.contains("Bogus"),
		"the refusal must name the outcome, got: {Fault}"
	);

	let Empty = Store::Export::Type {
		Outcome:String::new(),
		..Step()
	};

	assert!(
		Store::Export::Write(&Store, &[Empty]).is_err(),
		"an empty outcome is refused at write"
	);
}

#[test]
fn export_consistent_passes_on_a_scratch_store() {
	let Fixture = Fixture::New("consistent");

	let Store = Fixture.Store();

	Store::Export::Write(&Store, &[Step()]).expect("writes the step");

	let Problems =
		Store::Export::Consistent(&Store).expect("runs the consistent check");

	assert!(Problems.is_empty(), "a valid step has no problems: {Problems:?}");

	let Descriptor = Store::Family::All()
		.into_iter()
		.find(|Each| Each.Name == "Export")
		.expect("the export family is registered");

	assert_eq!(Descriptor.Check, "Export_Consistent");
}

#[test]
fn plan_derives_one_pending_step_per_export_hook_in_order() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	let Steps = Store::Export::Plan(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps");

	assert_eq!(
		Steps.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec![
			"export/resolve",
			"export/derive",
			"export/compile",
			"export/stage",
			"export/build",
			"export/package",
			"export/verify",
			"export/settle",
		],
		"the plan has one step per hook, excluding retire, in port order"
	);

	for Each in &Steps {
		assert_eq!(Each.Profile, "debug-mountain");

		assert_eq!(Each.Input, "input-abc");

		assert_eq!(Each.Outcome, "Pending");

		assert!(Each.Command.is_empty());

		assert!(Each.Gate.is_empty());

		assert!(Each.Receipt.is_empty());

		assert_eq!(Each.Digest.len(), 64, "digest `{}` is 64 hex", Each.Digest);

		assert!(
			Each.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),
			"digest `{}` is hex",
			Each.Digest
		);
	}

	let Distinct:std::collections::BTreeSet<&str> =
		Steps.iter().map(|Each| Each.Digest.as_str()).collect();

	assert_eq!(Distinct.len(), Steps.len(), "every step digest is distinct");
}

#[test]
fn plan_digest_is_deterministic_and_profile_sensitive() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	let First = Store::Export::Plan(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps");

	let Again = Store::Export::Plan(&Port, "debug-mountain", "input-abc")
		.expect("plans the same steps again");

	let Other = Store::Export::Plan(&Port, "web-browser", "input-abc")
		.expect("plans another profile");

	assert_eq!(
		Store::Export::Plan_Digest(&First),
		Store::Export::Plan_Digest(&Again),
		"the same plan has the same digest"
	);

	assert_ne!(
		Store::Export::Plan_Digest(&First),
		Store::Export::Plan_Digest(&Other),
		"a different profile has a different plan digest"
	);

	assert_eq!(Store::Export::Plan_Digest(&First).len(), 64);
}

#[test]
fn plan_refuses_an_empty_profile_and_a_retire_only_port() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	let Fault = Store::Export::Plan(&Port, "", "input-abc").unwrap_err();

	assert_eq!(Fault, "an export plan needs a profile");

	let Retire_Only = Store::Port::Type {
		Id:String::from("Procedure/Retire"),

		Hooks:vec![String::from("retire")],

		..Port.clone()
	};

	let Fault =
		Store::Export::Plan(&Retire_Only, "debug-mountain", "input-abc")
			.unwrap_err();

	assert_eq!(Fault, "port `Procedure/Retire` declares no steps");
}

#[test]
fn export_write_accepts_planned_rows_in_a_scratch_store() {
	let Fixture = Fixture::New("plan");

	let Store = Fixture.Store();

	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	let Steps = Store::Export::Plan(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps");

	Store::Export::Write(&Store, &Steps).expect("writes the planned steps");

	let Rows = Store::Export::Read(&Store).expect("reads the planned steps");

	assert_eq!(Rows.len(), Steps.len());

	for Each in &Steps {
		assert!(
			Rows.iter().any(|Row| Row == Each),
			"planned step `{}` round-trips",
			Each.Id
		);
	}
}
