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

/// The planned steps for `Procedure/Export`.
fn Planned() -> Vec<Store::Export::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	Store::Export::Plan(&Port, "debug-mountain", "input-abc")
		.expect("plans the export steps")
}

#[test]
fn advance_moves_pending_to_ran_and_records_its_evidence() {
	let Steps = Planned();

	let Updated = Store::Export::Advance(
		&Steps,
		"derive",
		"Ran",
		"digest-1",
		"store export derive",
		"cargo test -p Store",
		"r1",
	)
	.expect("advances the derive step");

	assert_eq!(Updated.len(), Steps.len(), "the plan keeps its steps");

	let Step = Updated
		.iter()
		.find(|Each| Each.Id == "export/derive")
		.expect("the derive step survives");

	assert_eq!(Step.Outcome, "Ran");

	assert_eq!(Step.Digest, "digest-1");

	assert_eq!(Step.Command, "store export derive");

	assert_eq!(Step.Gate, "cargo test -p Store");

	assert_eq!(Step.Receipt, "r1");

	for Each in &Updated {
		if Each.Id == "export/derive" {
			continue;
		}

		let Before = Steps
			.iter()
			.find(|One| One.Id == Each.Id)
			.expect("every step existed before");

		assert_eq!(Each, Before, "other steps are untouched");
	}
}

#[test]
fn advance_moves_ran_to_settled() {
	let Steps = Planned();

	let Ran = Store::Export::Advance(
		&Steps,
		"settle",
		"Ran",
		"digest-1",
		"cmd",
		"gate",
		"r1",
	)
	.expect("moves settle to Ran");

	let Settled = Store::Export::Advance(
		&Ran,
		"settle",
		"Settled",
		"digest-2",
		"cmd2",
		"gate2",
		"r2",
	)
	.expect("moves settle to Settled");

	let Step = Settled
		.iter()
		.find(|Each| Each.Id == "export/settle")
		.expect("the settle step survives");

	assert_eq!(Step.Outcome, "Settled");

	assert_eq!(Step.Digest, "digest-2");

	assert_eq!(Step.Receipt, "r2");
}

#[test]
fn advance_refuses_an_unknown_hook_by_name() {
	let Steps = Planned();

	let Fault =
		Store::Export::Advance(&Steps, "bogus", "Ran", "digest-1", "cmd", "gate", "r1")
			.unwrap_err();

	assert!(
		Fault.contains("bogus"),
		"the refusal must name the hook, got: {Fault}"
	);
}

#[test]
fn advance_refuses_an_invalid_outcome_by_name() {
	let Steps = Planned();

	let Fault = Store::Export::Advance(
		&Steps,
		"derive",
		"Bogus",
		"digest-1",
		"cmd",
		"gate",
		"r1",
	)
	.unwrap_err();

	assert!(
		Fault.contains("Bogus"),
		"the refusal must name the outcome, got: {Fault}"
	);
}

#[test]
fn advance_refuses_a_step_that_is_not_pending() {
	let Steps = Planned();

	let Ran = Store::Export::Advance(
		&Steps,
		"derive",
		"Ran",
		"digest-1",
		"cmd",
		"gate",
		"r1",
	)
	.expect("moves derive to Ran");

	let Fault = Store::Export::Advance(
		&Ran,
		"derive",
		"Ran",
		"digest-2",
		"cmd2",
		"gate2",
		"r2",
	)
	.unwrap_err();

	assert!(
		Fault.contains("export/derive") && Fault.contains("Ran"),
		"the refusal must name the step and outcomes, got: {Fault}"
	);

	let Pending_Settled = Store::Export::Advance(
		&Steps,
		"compile",
		"Settled",
		"digest-1",
		"cmd",
		"gate",
		"r1",
	)
	.unwrap_err();

	assert!(
		Pending_Settled.contains("export/compile")
			&& Pending_Settled.contains("Pending")
			&& Pending_Settled.contains("Settled"),
		"a Pending step cannot jump to Settled, got: {Pending_Settled}"
	);
}

#[test]
fn advance_refuses_an_empty_digest_on_ran_or_settled() {
	let Steps = Planned();

	let Fault =
		Store::Export::Advance(&Steps, "derive", "Ran", "", "cmd", "gate", "r1")
			.unwrap_err();

	assert!(
		Fault.contains("export/derive") && Fault.contains("needs a digest"),
		"the refusal must name the step and the digest, got: {Fault}"
	);

	let Ran = Store::Export::Advance(
		&Steps,
		"derive",
		"Ran",
		"digest-1",
		"cmd",
		"gate",
		"r1",
	)
	.expect("moves derive to Ran");

	let Fault =
		Store::Export::Advance(&Ran, "derive", "Settled", "", "cmd", "gate", "r2")
			.unwrap_err();

	assert!(
		Fault.contains("export/derive") && Fault.contains("needs a digest"),
		"a Settled step also needs a digest, got: {Fault}"
	);
}

#[test]
fn advance_accepts_refused_from_pending_without_a_digest() {
	let Steps = Planned();

	let Refused = Store::Export::Advance(
		&Steps,
		"compile",
		"Refused",
		"",
		"cmd",
		"gate",
		"r1",
	)
	.expect("a refused step needs no digest");

	let Step = Refused
		.iter()
		.find(|Each| Each.Id == "export/compile")
		.expect("the compile step survives");

	assert_eq!(Step.Outcome, "Refused");
}

#[test]
fn handlers_equal_the_non_retire_hooks_of_the_export_port_in_order() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Export")
		.expect("the export port is declared");

	let Expected:Vec<&str> = Port
		.Hooks
		.iter()
		.filter(|Each| Each.as_str() != "retire")
		.map(|Each| Each.as_str())
		.collect();

	assert_eq!(
		Store::Export::Handlers,
		Expected.as_slice(),
		"Handlers is the non-retire hooks of Procedure/Export in port order"
	);
}

/// The planned steps advanced through `Ran` to `Settled`, one hook at a time.
fn Settled() -> Vec<Store::Export::Type> {
	let mut Steps = Planned();

	for Hook in Store::Export::Handlers {
		let Ran = Store::Export::Advance(
			&Steps,
			Hook,
			"Ran",
			&format!("ran-{Hook}"),
			&format!("cmd-{Hook}"),
			&format!("gate-{Hook}"),
			&format!("r-{Hook}"),
		)
		.expect("advances the step to Ran");

		Steps = Store::Export::Advance(
			&Ran,
			Hook,
			"Settled",
			&format!("settled-{Hook}"),
			&format!("cmd-{Hook}"),
			&format!("gate-{Hook}"),
			&format!("r-{Hook}"),
		)
		.expect("advances the step to Settled");
	}

	Steps
}

#[test]
fn receipt_derives_from_all_eight_settled_steps() {
	let Steps = Settled();

	assert_eq!(Steps.len(), 8, "the plan has eight non-retire steps");

	assert!(
		Steps.iter().all(|Each| Each.Outcome == "Settled"),
		"every step is Settled"
	);

	let Receipt = Store::Export::Receipt(&Steps).expect("derives the receipt");

	assert_eq!(Receipt.Element, "Maintain");

	assert_eq!(Receipt.Rule, "Procedure/Export");

	assert_eq!(Receipt.Revision, "input-abc");

	assert_eq!(Receipt.Output, Store::Export::Plan_Digest(&Steps));

	assert_eq!(Receipt.Gate, "Every_Settled_Export_Has_A_Receipt");

	assert_eq!(Receipt.Verdict, "admitted");

	let Prefix:String = Receipt.Output.chars().take(12).collect();

	assert_eq!(Receipt.Id, format!("debug-mountain-{Prefix}"));
}

#[test]
fn receipt_refuses_an_empty_plan() {
	let Fault = Store::Export::Receipt(&[]).unwrap_err();

	assert_eq!(Fault, "an export receipt needs steps");
}

#[test]
fn receipt_refuses_a_pending_or_ran_step_by_name() {
	let Pending = Planned();

	let Fault = Store::Export::Receipt(&Pending).unwrap_err();

	assert_eq!(
		Fault,
		"export step `export/resolve` is Pending: only a settled plan has a \
		 receipt"
	);

	let Ran = Store::Export::Advance(
		&Pending,
		"derive",
		"Ran",
		"digest-1",
		"cmd",
		"gate",
		"r1",
	)
	.expect("moves derive to Ran");

	let Fault = Store::Export::Receipt(&Ran).unwrap_err();

	assert_eq!(
		Fault,
		"export step `export/resolve` is Pending: only a settled plan has a \
		 receipt"
	);

	let Ran_Only:Vec<Store::Export::Type> = Settled()
		.into_iter()
		.map(|Each| {
			if Each.Id == "export/derive" {
				Store::Export::Type {
					Outcome:String::from("Ran"),
					..Each
				}
			} else {
				Each
			}
		})
		.collect();

	let Fault = Store::Export::Receipt(&Ran_Only).unwrap_err();

	assert_eq!(
		Fault,
		"export step `export/derive` is Ran: only a settled plan has a receipt"
	);
}

#[test]
fn the_settled_receipt_check_diagnoses_a_missing_receipt_and_passes_with_it() {
	let Fixture = Fixture::New("receipt-check");

	let Store = Fixture.Store();

	Store::Capability::Write(&Store, &Store::Capability::Defaults())
		.expect("writes capabilities");

	Store::Composition::Write(&Store, &Store::Composition::Defaults())
		.expect("writes compositions");

	Store::Route::Write(&Store, &Store::Route::Defaults())
		.expect("writes routes");

	Store::Selection::Write(&Store, &Store::Selection::Defaults())
		.expect("writes selections");

	Store::Export::Write(&Store, &Planned()).expect("writes the pending plan");

	let Diagnostics = Store::Check::Run(&Store).expect("runs checks");

	let Bad:Vec<&Store::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Every_Settled_Export_Has_A_Receipt")
		.collect();

	assert!(
		Bad.is_empty(),
		"a plan with a Pending step requires no receipt: {Bad:?}"
	);

	let Steps = Settled();

	Store::Export::Write(&Store, &Steps).expect("writes the settled steps");

	let Rows = Store::Export::Read(&Store).expect("reads the settled steps");

	let Diagnostics = Store::Check::Run(&Store).expect("runs checks");

	let Bad:Vec<&Store::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Every_Settled_Export_Has_A_Receipt")
		.collect();

	assert_eq!(
		Bad.len(),
		1,
		"a settled plan without a receipt is diagnosed: {Bad:?}"
	);

	let Prefix:String =
		Store::Export::Plan_Digest(&Rows).chars().take(12).collect();

	assert!(
		Bad[0].Message.contains(&Prefix),
		"the diagnostic names the digest prefix `{Prefix}`, got: {}",
		Bad[0].Message
	);

	let Receipt = Store::Export::Receipt(&Rows).expect("derives the receipt");

	Store::Receipt::Write(&Store, &[Receipt]).expect("writes the receipt");

	let Diagnostics = Store::Check::Run(&Store).expect("runs checks");

	let Bad:Vec<&Store::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Every_Settled_Export_Has_A_Receipt")
		.collect();

	assert!(
		Bad.is_empty(),
		"a settled plan with its receipt is clean: {Bad:?}"
	);
}

/// The planned steps advanced through `Ran` only, one hook at a time.
fn Ran() -> Vec<Store::Export::Type> {
	let mut Steps = Planned();

	for Hook in Store::Export::Handlers {
		Steps = Store::Export::Advance(
			&Steps,
			Hook,
			"Ran",
			&format!("d-{Hook}"),
			&format!("cmd-{Hook}"),
			&format!("gate-{Hook}"),
			"",
		)
		.expect("advances the step to Ran");
	}

	Steps
}

#[test]
fn settle_moves_all_eight_ran_steps_to_settled_with_the_receipt_id() {
	let Steps = Ran();

	assert_eq!(Steps.len(), 8, "the plan has eight non-retire steps");

	assert!(
		Steps.iter().all(|Each| Each.Outcome == "Ran"),
		"every step is Ran before settling"
	);

	let Settled = Store::Export::Settle(&Steps, "debug-mountain-abc")
		.expect("settles the ran plan");

	assert_eq!(Settled.len(), Steps.len(), "the plan keeps its steps");

	for Step in &Settled {
		assert_eq!(Step.Outcome, "Settled");

		assert_eq!(Step.Receipt, "debug-mountain-abc");

		let Hook = Step.Id.strip_prefix("export/").expect("step has hook id");

		assert_eq!(Step.Digest, format!("d-{Hook}"));

		assert_eq!(Step.Command, format!("cmd-{Hook}"));

		assert_eq!(Step.Gate, format!("gate-{Hook}"));

		let Before = Steps
			.iter()
			.find(|One| One.Id == Step.Id)
			.expect("every step existed before");

		assert_eq!(Step.Profile, Before.Profile);

		assert_eq!(Step.Input, Before.Input);

		assert_eq!(Step.Digest, Before.Digest);

		assert_eq!(Step.Command, Before.Command);

		assert_eq!(Step.Gate, Before.Gate);
	}

	let Receipt =
		Store::Export::Receipt(&Settled).expect("derives the receipt");

	assert_eq!(
		Receipt.Output,
		Store::Export::Plan_Digest(&Settled),
		"the receipt output is the settled plan digest"
	);
}

#[test]
fn settle_refuses_an_empty_plan() {
	let Fault = Store::Export::Settle(&[], "debug-mountain-abc").unwrap_err();

	assert_eq!(Fault, "an export plan needs steps");
}

#[test]
fn settle_refuses_a_pending_step_by_name() {
	let Steps = Planned();

	let Fault = Store::Export::Settle(&Steps, "debug-mountain-abc")
		.unwrap_err();

	assert_eq!(
		Fault,
		"export step `export/resolve` is Pending: only a ran step settles"
	);
}

#[test]
fn settle_refuses_a_refused_step_by_name() {
	let Refused:Vec<Store::Export::Type> = Ran()
		.into_iter()
		.map(|Each| {
			if Each.Id == "export/compile" {
				Store::Export::Type {
					Outcome:String::from("Refused"),
					..Each
				}
			} else {
				Each
			}
		})
		.collect();

	let Fault = Store::Export::Settle(&Refused, "debug-mountain-abc")
		.unwrap_err();

	assert!(
		Fault.contains("export/compile") && Fault.contains("Refused"),
		"the refusal must name the step and outcome, got: {Fault}"
	);
}

#[test]
fn settle_refuses_an_empty_receipt_id() {
	let Steps = Ran();

	let Fault = Store::Export::Settle(&Steps, "").unwrap_err();

	assert_eq!(Fault, "a settled step needs a receipt id");
}

#[test]
fn settle_refuses_a_step_id_without_the_export_prefix() {
	let mut Steps = Ran();

	Steps[0].Id = String::from("derive");

	let Fault = Store::Export::Settle(&Steps, "debug-mountain-abc")
		.unwrap_err();

	assert!(
		Fault.contains("derive") && Fault.contains("has no hook id"),
		"the refusal must name the step, got: {Fault}"
	);
}
