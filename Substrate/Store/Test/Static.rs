//! # Store::Test::Static: lifecycle machines, tree grouping and the chain from facts to declarations
//!
//! ## Contract
//!
//! - `Port::Lifecycle` MUST walk the declared hooks for `Procedure/Assembly`,
//!   `Procedure/Infer`, `Procedure/Substitute` and `Procedure/Export`, loop
//!   from `settle` to the first hook, reach `Retired` on `retire`, and use only
//!   declared hooks as events.
//! - `Tree::Of` MUST accept valid `vs/...` module paths and MUST return `None`
//!   for empty, too-short or trailing-slash paths.
//! - Every `Family::All` descriptor MUST have non-empty name/title/field, a
//!   `_Consistent` check, a unique name and working count/id readers.
//! - `Turn::Record` MUST append turns with increasing sequence and
//!   `Turn::Export` MUST emit one JSONL line per turn; `Session::Finish` MUST
//!   update the session row in place.
//! - `Candidate::Admit` MUST require a tool, input digest and output;
//!   `Adapter::Validate` MUST refuse absolute/home roots and empty phases;
//!   `Composition::Provides_Capability` MUST refuse an unknown root and accept
//!   an empty capability id.
//! - `Tree::Derive` MUST group module services into trees and fold contribution
//!   prefixes; `Rail::Reduce` plus `Manifest::Derive_From_Rails` MUST include
//!   capabilities reachable through roots and forbid the rest.
//!
//! ## Limits
//!
//! - Exercises defaults and scratch fixtures; no external tool is invoked and
//!   counts are tied to the default rows.
//! - The chain test asserts `Headless` inclusion/forbiddance and Cfg
//!   subscriptions for compiled capabilities only.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

mod Support;

use Support::Fixture;

#[test]
fn the_lifecycle_walks_the_assembly_hooks() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Assembly")
		.expect("the assembly port is declared");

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

#[test]
fn the_infer_port_declares_its_hooks_and_chains_its_lifecycle() {
	let Port = Store::Port::Defaults()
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

	let Assembly = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Assembly")
		.expect("the assembly port is still declared");

	assert_eq!(
		Assembly.Hooks,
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

	let Export = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is still declared");

	assert_eq!(
		Export.Hooks,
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

#[test]
fn the_substitute_port_declares_its_hooks_and_chains_its_lifecycle() {
	let Port = Store::Port::Defaults()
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

#[test]
fn the_tree_path_parser_refuses_odd_modules() {
	for Module in [
		"",
		"vs",
		"vs/",
		"vs/workbench",
		"vs/workbench/contrib",
		"vs/workbench/contrib/",
		"vs/workbench/services/",
		"vs/platform/",
		"not/vs/path",
		"vs//contrib/x",
		"vs/\u{00e9}/contrib/x",
	] {
		let _ = Store::Tree::Of(Module);
	}

	assert!(
		Store::Tree::Of("vs/workbench/contrib/terminal/browser/terminal.ts")
			.is_some()
	);

	assert!(Store::Tree::Of("vs/platform/files/common/files.ts").is_some());

	assert!(Store::Tree::Of("").is_none());

	assert!(Store::Tree::Of("vs").is_none());

	assert!(Store::Tree::Of("vs/workbench").is_none());

	assert!(Store::Tree::Of("vs/workbench/contrib/").is_none());
}

#[test]
fn every_family_descriptor_is_well_formed() {
	let Fixture = Fixture::New("families");

	let Store = Fixture.Store();

	Tabular::Open::Write(&Store).expect("creates the scratch store");

	let Families = Store::Family::All();

	assert!(!Families.is_empty(), "the registry has families");

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for One in Families {
		assert!(!One.Name.is_empty(), "family name");

		assert!(!One.Title.is_empty(), "{} title", One.Name);

		assert!(!One.Field.is_empty(), "{} fields", One.Name);

		assert!(
			One.Check.ends_with("_Consistent"),
			"{} check `{}`",
			One.Name,
			One.Check
		);

		assert!(Seen.insert(One.Name), "duplicate family `{}`", One.Name);

		assert!((One.Count)(&Store).is_ok(), "{} count", One.Name);

		assert!((One.IDs)(&Store).is_ok(), "{} ids", One.Name);
	}
}

#[test]
fn the_turns_append_and_export() {
	let Fixture = Fixture::New("turn");

	let Store = Fixture.Store();

	Store::Session::Ensure(&Store, "s1", "t0", "r", "c").expect("session");

	let First = Store::Turn::Record(
		&Store,
		"s1",
		"Model",
		"state",
		&[],
		"a",
		"b",
		&[],
		"ok",
	)
	.expect("first turn");

	assert_eq!(First.Seq, 1);

	let Second = Store::Turn::Record(
		&Store,
		"s1",
		"Model",
		"diff",
		&[],
		"b",
		"c",
		&[],
		"ok",
	)
	.expect("second turn");

	assert_eq!(Second.Seq, 2);

	let Rows = Store::Turn::Read(&Store).expect("reads turns");

	assert_eq!(Rows.len(), 2, "append mode keeps both turns");

	let Text = Store::Turn::Export(&Store, "s1").expect("exports");

	assert_eq!(Text.lines().count(), 2, "one JSONL line per turn");

	Store::Session::Finish(&Store, "s1", "t9").expect("finishes");

	let Sessions = Store::Session::Read(&Store).expect("reads sessions");

	assert_eq!(Sessions.len(), 1);

	assert_eq!(Sessions[0].Ended, "t9", "the session row was updated in place");
}

#[test]
fn admission_requires_provenance() {
	let Fixture = Fixture::New("admit");

	let Store = Fixture.Store();

	let Evidence = vec![String::from("review")];

	Store::Candidate::Propose(
		&Store,
		"c1",
		"registerFoo",
		"FactKind",
		"mined",
		&Evidence,
		"Rest-facts",
	)
	.expect("proposes");

	assert!(
		Store::Candidate::Admit(&Store, "c1", "", "in", "out").is_err(),
		"an admission without a tool is refused"
	);

	assert!(
		Store::Candidate::Admit(&Store, "c1", "review", "", "out").is_err(),
		"an admission without an input digest is refused"
	);

	let Admitted = Store::Candidate::Admit(&Store, "c1", "review", "in", "out")
		.expect("admits");

	assert_eq!(Admitted.Status, "Admitted");

	assert_eq!(Admitted.Tool, "review");

	assert_eq!(Admitted.Input, "in");

	assert_eq!(Admitted.Output, "out");

	let Admitted_Only =
		Store::Candidate::Admitted(&Store).expect("admitted view");

	assert_eq!(Admitted_Only.len(), 1, "the admitted view lists it");
}

#[test]
fn the_adapter_refuses_machine_paths() {
	let Good = Store::Adapter::Type {
		Apply:String::from("apply"),

		Derive:String::from("derive"),

		Element:String::from("Maintain"),

		Gate:String::from("gate"),

		ID:String::from("Maintain"),

		Metric:String::from("metric"),

		Phases:vec![String::from("derive"), String::from("gate")],

		Root:String::from("Element/Maintain"),
	};

	assert!(
		Store::Adapter::Validate(std::path::Path::new("."), &Good).is_ok(),
		"a relative element root is valid"
	);

	let Machine = Store::Adapter::Type {
		Root:String::from("/Users/x/Land"),
		..Good.clone()
	};

	assert!(
		Store::Adapter::Validate(std::path::Path::new("."), &Machine).is_err(),
		"an absolute root is refused"
	);

	let Home =
		Store::Adapter::Type { Root:String::from("~/Land"), ..Good.clone() };

	assert!(
		Store::Adapter::Validate(std::path::Path::new("."), &Home).is_err(),
		"a home root is refused"
	);

	let Windows = Store::Adapter::Type {
		Root:String::from("C:\\Users\\x\\Land"),
		..Good.clone()
	};

	assert!(
		Store::Adapter::Validate(std::path::Path::new("."), &Windows).is_err(),
		"a Windows absolute root is refused"
	);

	let Drive = Store::Adapter::Type {
		Root:String::from("C:/Land"),
		..Good.clone()
	};

	assert!(
		Store::Adapter::Validate(std::path::Path::new("."), &Drive).is_err(),
		"a drive-letter root is refused"
	);

	let No_Phases = Store::Adapter::Type { Phases:Vec::new(), ..Good.clone() };

	assert!(
		Store::Adapter::Validate(std::path::Path::new("."), &No_Phases)
			.is_err(),
		"an adapter without phases is refused"
	);
}

#[test]
fn the_port_emits_tokens() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Assembly")
		.expect("the assembly port");

	let Text = Store::Emit::Port(&Port).expect("emits the port tokens");

	for Expected in [
		"pub const PORT",
		"Procedure/Assembly",
		"pub const LIFECYCLE",
		"pub const HOOKS",
		"pub const TRANSITION",
		"hook:retire",
		"Retired",
	] {
		assert!(Text.contains(Expected), "missing `{Expected}` in:\n{Text}");
	}
}

#[test]
fn the_closure_refuses_unknown_roots() {
	let Capabilities = Store::Capability::Defaults();

	let Compositions = Store::Composition::Defaults();

	let Headless = Compositions
		.iter()
		.find(|Each| Each.ID == "Headless")
		.expect("Headless");

	let Desktop = Compositions
		.iter()
		.find(|Each| Each.ID == "Desktop+Sky")
		.expect("Desktop+Sky");

	let Doc = Capabilities
		.iter()
		.find(|Each| Each.ID == "DocumentService")
		.expect("DocumentService");

	assert!(
		Store::Composition::Provides_Capability(Headless, Doc),
		"the files root provides DocumentService"
	);

	let Unknown = Store::Composition::Type {
		Capabilities:Vec::new(),

		ID:String::from("Unknown"),

		Roots:vec![String::from("nope")],
	};

	assert!(
		!Store::Composition::Provides_Capability(&Unknown, Doc),
		"an unknown root provides nothing"
	);

	assert!(!Store::Composition::Provides_With(
		&Capabilities,
		&Unknown,
		"DocumentService"
	));

	assert!(Store::Composition::Provides_With(
		&Capabilities,
		&Desktop,
		"DocumentService"
	));

	let Treeless = Store::Capability::Type {
		Compiled:false,

		Feature:String::from("treeless"),

		ID:String::from("Treeless"),

		Provided_By:String::from("Store"),

		Tokens:Vec::new(),

		Tree:String::new(),
	};

	assert!(
		!Store::Composition::Provides_Capability(&Unknown, &Treeless),
		"a capability without a tree is not provided by roots"
	);

	assert!(
		Store::Composition::Provides(&Unknown, ""),
		"an empty capability id is always provided"
	);
}

#[test]
fn the_tree_groups_modules_and_folds_contributions() {
	let Fixture = Fixture::New("tree");

	let Store = Fixture.Store();

	let Row = |ID:&str, Symbol:&str, Module:&str| {
		Store::Service::Type {
			Dependents:0,

			Derivation:String::from("test"),

			ID:String::from(ID),

			Line:Some(1),

			Module:String::from(Module),

			Resolution:Store::Service::Resolution {
				Evidence:String::from("createDecorator('...')"),

				Key:String::from("Id"),

				Mechanism:String::from("createDecorator"),

				Module:String::from(
					"vs/platform/instantiation/common/instantiation.ts",
				),
			},

			Side:String::from("both"),

			SourceSha256:None,

			Symbol:String::from(Symbol),

			Type:String::new(),
		}
	};

	Store::Service::Write(
		&Store,
		&[
			Row(
				"terminalService",
				"ITerminalService",
				"vs/platform/terminal/common/terminal.ts",
			),
			Row(
				"terminalChatService",
				"ITerminalChatService",
				"vs/workbench/contrib/terminal/browser/terminal.ts",
			),
			Row(
				"terminalContribService",
				"ITerminalContribService",
				"vs/workbench/contrib/terminalContrib/browser/x.ts",
			),
			Row(
				"commandsService",
				"ICommandsService",
				"vs/platform/commands/common/commands.ts",
			),
		],
	)
	.expect("writes services");

	let Trees = Store::Tree::Derive(&Store).expect("derives trees");

	let Terminal =
		Trees.iter().find(|Each| Each.ID == "terminal").expect("terminal tree");

	assert_eq!(
		Terminal.Services, 3,
		"contrib, contribContrib and platform fold"
	);

	assert_eq!(
		Terminal.Prefixes,
		vec![
			String::from("vs/platform/terminal"),
			String::from("vs/workbench/contrib/terminal"),
			String::from("vs/workbench/contrib/terminalContrib"),
		]
	);

	assert_eq!(Terminal.Element, "Sky", "majority of rows are workbench");

	let Commands =
		Trees.iter().find(|Each| Each.ID == "commands").expect("commands tree");

	assert_eq!(Commands.Element, "Wind", "platform rows are Wind");

	assert_eq!(Commands.Services, 1);
}

#[test]
fn the_lifecycle_survives_odd_ports() {
	for Hooks in [
		vec![],
		vec![String::from("begin")],
		vec![String::from("begin"), String::from("retire")],
		vec![String::from("a"), String::from("a")],
	] {
		let Port = Store::Port::Type {
			Contract:String::from("c"),

			Hooks,

			ID:String::from("P"),

			Lifecycle:String::from("P"),
		};

		let _ = Store::Port::Lifecycle(&Port);
	}

	let Empty = Store::Port::Type {
		Contract:String::from("c"),

		Hooks:Vec::new(),

		ID:String::from("P"),

		Lifecycle:String::from("P"),
	};

	assert!(Store::Port::Lifecycle(&Empty).is_empty(), "no hooks, no machine");

	let Duplicate = Store::Port::Type {
		Contract:String::from("c"),

		Hooks:vec![String::from("begin"), String::from("begin")],

		ID:String::from("D"),

		Lifecycle:String::from("D"),
	};

	assert!(
		Store::Port::Validate(std::path::Path::new("."), &Duplicate).is_err(),
		"duplicate hooks are refused at write"
	);

	let Blank = Store::Port::Type {
		Contract:String::from("c"),

		Hooks:vec![String::from("")],

		ID:String::from("B"),

		Lifecycle:String::from("B"),
	};

	assert!(
		Store::Port::Validate(std::path::Path::new("."), &Blank).is_err(),
		"empty hooks are refused at write"
	);
}

#[test]
fn the_chain_declares_from_the_facts() {
	let Fixture = Fixture::New("chain");

	let Store = Fixture.Store();

	Store::Port::Write(&Store, &Store::Port::Defaults()).expect("writes ports");

	let mut Machines = Store::Machine::Defaults();

	for Port in Store::Port::Defaults() {
		Machines.extend(Store::Port::Lifecycle(&Port));
	}

	Store::Machine::Write(&Store, &Machines).expect("writes machines");

	Store::Capability::Write(&Store, &Store::Capability::Defaults())
		.expect("writes capabilities");

	Store::Composition::Write(&Store, &Store::Composition::Defaults())
		.expect("writes compositions");

	Store::Selection::Write(&Store, &Store::Selection::Defaults())
		.expect("writes selections");

	Store::Route::Write(&Store, &Store::Route::Defaults())
		.expect("writes routes");

	let Trees = Store::Tree::Derive(&Store).expect("derives trees");

	Store::Tree::Write(&Store, &Trees).expect("writes trees");

	let Capabilities =
		Store::Capability::Derive(&Store).expect("derives capabilities");

	Store::Capability::Write(&Store, &Capabilities)
		.expect("writes capabilities");

	let Subscriptions = Store::Subscription::Derive(&Capabilities);

	Store::Subscription::Write(&Store, &Subscriptions)
		.expect("writes subscriptions");

	let Compositions =
		Store::Composition::Read(&Store).expect("reads compositions");

	let Routes = Store::Route::Read(&Store).expect("reads routes");

	let Active = Store::Selection::Active(&Store).expect("active selection");

	let (Rails, _) = Store::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Active.Composition,
		&[],
	)
	.expect("reduces rails");

	assert!(
		Rails.iter().any(|Each| {
			Each.ID == "Capability/DocumentService" && Each.State == "On"
		}),
		"the active composition provides DocumentService"
	);

	let (Headless_Rails, _) = Store::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		"Headless",
		&[],
	)
	.expect("reduces Headless rails");

	let Headless = Compositions
		.iter()
		.find(|Each| Each.ID == "Headless")
		.expect("Headless is declared");

	let Manifest = Store::Manifest::Derive_From_Rails(
		Headless,
		&Headless_Rails,
		&Capabilities,
		&Routes,
	);

	assert!(
		Manifest.Included.iter().any(|Each| Each == "cap:DocumentService"),
		"Headless includes DocumentService through the files tree root"
	);

	assert!(
		Manifest.Forbidden.iter().any(|Each| Each == "cap:CommandRelay"),
		"Headless forbids CommandRelay"
	);

	for Cap in Capabilities.iter().filter(|Each| Each.Compiled) {
		let Flag = Compositional::Cfg::Capability_Name(&Cap.Feature);

		assert!(
			Subscriptions
				.iter()
				.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag),
			"missing Cfg subscription for `{Flag}`"
		);
	}
}
