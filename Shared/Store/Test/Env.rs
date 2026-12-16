//! The environment: the lifecycle machine drives the chain from facts to declarations.
//!
//! The environment test is the primary subject of this crate: the port's hooks
//! walk a lifecycle, the source facts derive the trees, the trees derive the
//! capabilities and subscriptions, the selection closes the rails, and the
//! manifest is the declaration of what is included and forbidden.

use std::path::PathBuf;

/// A scratch store, removed when the test ends.
struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("store-env-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}

	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

#[test]
fn the_lifecycle_walks_the_assembly_hooks() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Assembly")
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

	for Hook in ["begin", "derive", "gate", "measure", "apply", "settle", "begin"]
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
fn the_tree_path_parser_refuses_odd_modules() {
	for Module in [
		"", "vs", "vs/", "vs/workbench", "vs/workbench/contrib",
		"vs/workbench/contrib/", "vs/workbench/services/", "vs/platform/",
		"not/vs/path", "vs//contrib/x", "vs/\u{00e9}/contrib/x",
	] {
		let _ = Store::Tree::Of(Module);
	}

	assert!(Store::Tree::Of("vs/workbench/contrib/terminal/browser/terminal.ts").is_some());

	assert!(Store::Tree::Of("vs/platform/files/common/files.ts").is_some());

	assert!(Store::Tree::Of("").is_none());

	assert!(Store::Tree::Of("vs").is_none());

	assert!(Store::Tree::Of("vs/workbench").is_none());

	assert!(Store::Tree::Of("vs/workbench/contrib/").is_none());
}

#[test]
fn the_port_emits_tokens() {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Assembly")
		.expect("the assembly port");

	let Text = Store::Emit::Port(&Port).expect("emits the port tokens");

	for Expected in [
		"pub const PORT",
		"Procedure/Assembly",
		"pub const LIFECYCLE",
		"pub const HOOKS",
		"pub const TRANSITIONS",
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
		.find(|Each| Each.Id == "Headless")
		.expect("Headless");

	let Desktop = Compositions
		.iter()
		.find(|Each| Each.Id == "Desktop+Sky")
		.expect("Desktop+Sky");

	let Doc = Capabilities
		.iter()
		.find(|Each| Each.Id == "DocumentService")
		.expect("DocumentService");

	assert!(
		Store::Composition::Provides_Capability(Headless, Doc),
		"the files root provides DocumentService"
	);

	let Unknown = Store::Composition::Type {
		Id:String::from("Unknown"),

		Capabilities:Vec::new(),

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
		Id:String::from("Treeless"),

		Provided_By:String::from("Store"),

		Compiled:false,

		Feature:String::from("treeless"),

		Tree:String::new(),

		Tokens:Vec::new(),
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

	let Row = |Id:&str, Symbol:&str, Module:&str| Store::Service::Type {
		Id:String::from(Id),

		Symbol:String::from(Symbol),

		Module:String::from(Module),

		Line:Some(1),

		SourceSha256:None,

		Side:String::from("both"),

		Dependents:0,

		Resolution:Store::Service::Resolution {
			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),

			Key:String::from("Id"),

			Evidence:String::from("createDecorator('...')"),
		},

		Derivation:String::from("test"),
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

	let Terminal = Trees
		.iter()
		.find(|Each| Each.Id == "terminal")
		.expect("terminal tree");

	assert_eq!(Terminal.Services, 3, "contrib, contribContrib and platform fold");

	assert_eq!(
		Terminal.Prefixes,
		vec![
			String::from("vs/platform/terminal"),
			String::from("vs/workbench/contrib/terminal"),
			String::from("vs/workbench/contrib/terminalContrib"),
		]
	);

	assert_eq!(Terminal.Element, "Sky", "majority of rows are workbench");

	let Commands = Trees
		.iter()
		.find(|Each| Each.Id == "commands")
		.expect("commands tree");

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
			Id:String::from("P"),
			Hooks,
			Contract:String::from("c"),
			Lifecycle:String::from("P"),
		};

		let _ = Store::Port::Lifecycle(&Port);
	}

	let Empty = Store::Port::Type {
		Id:String::from("P"),
		Hooks:Vec::new(),
		Contract:String::from("c"),
		Lifecycle:String::from("P"),
	};

	assert!(Store::Port::Lifecycle(&Empty).is_empty(), "no hooks, no machine");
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

	Store::Route::Write(&Store, &Store::Route::Defaults()).expect("writes routes");

	let Trees = Store::Tree::Derive(&Store).expect("derives trees");

	Store::Tree::Write(&Store, &Trees).expect("writes trees");

	let Capabilities =
		Store::Capability::Derive(&Store).expect("derives capabilities");

	Store::Capability::Write(&Store, &Capabilities).expect("writes capabilities");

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
		Rails
			.iter()
			.any(|Each| Each.Id == "Capability/DocumentService"
				&& Each.State == "On"),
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
		.find(|Each| Each.Id == "Headless")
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
		let Flag = format!("land_cap_{}", Cap.Feature);

		assert!(
			Subscriptions
				.iter()
				.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag),
			"missing Cfg subscription for `{Flag}`"
		);
	}
}
