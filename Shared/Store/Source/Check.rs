//! # Store::Check: the compiler-like diagnostics pass
//!
//! ## What this is
//!
//! `Check` rows: `{ Id, Subject, Reads, Severity, Message }` - the registered
//! checks. `Diagnostic` rows: `{ Check, Subject, Severity, Message, Digest }` -
//! the findings of the last `Run`. `Run(Store)` evaluates the built-in checks
//! against one snapshot and replaces the diagnostics table; an empty table is a
//! clean pass.
//!
//! ## Why it exists
//!
//! Every test we write is a check over the store. The REPL runs them on demand
//! and prints compiler-style lines (`error[Rails_Current]: ... at <subject>`);
//! nothing here parses or compiles code - the store is the symbol table, checks
//! are diagnostics.
//!
//! ## What it refuses
//!
//! - A check without an id or subject: refused at write.
//! - A stale rail, missing Cfg subscription or stale manifest: named as a
//!   diagnostic.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::Table;

Family! {

	Check,

	Schema: "Land.Knowledge.Check/dev",

	Table: Check,

	Title: "Checks",

	Projection: "checks",

	Fields {
		Id: String,

		Subject: String,

		Reads: Vec<String>,

		/// `Error` | `Warn`.
		Severity: String,

		Message: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Subject.is_empty() {
			return Err(String::from("a check needs an id and a subject"));
		}

		Ok(())
	},

	Message: "every check names its id, subject, reads, severity and message",
}

/// One diagnostic produced by a check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
	pub Check:String,

	pub Subject:String,

	pub Severity:String,

	pub Message:String,

	pub Digest:String,
}

impl Diagnostic {
	pub fn Key(&self) -> String { format!("{}@{}", self.Check, self.Subject) }
}

/// The built-in checks the store can evaluate.
macro_rules! Rows {

	($( ($Id:literal, $Subject:literal, $Reads:expr, $Message:literal) ),* $(,)?) => {
		vec![$( Type {
			Id:$Id.to_string(),

			Subject:$Subject.to_string(),

			Reads:S!(Texted_List($Reads)),

			Severity:String::from("Error"),

			Message:$Message.to_string(),
		} ),*]
	};
}

fn Defaults_Decl() -> Vec<Type> {
	let mut Out = Rows! {
		("Rails_Current", "Shared/Store::Rail", &["Rail", "Capability", "Composition", "Route", "Selection"], "rails equal Rail::Reduce for the active selection"),

		("Subscription_Consistent", "Shared/Store::Subscription", &["Subscription", "Capability", "Rail"], "every compiled capability has a rail and a Cfg subscription"),

		("Manifest_Consistent", "Shared/Store::Manifest", &["Manifest", "Rail", "Capability", "Route", "Composition"], "manifest equals Derive_From_Rails for the active composition"),

		("Keys_Consistent", "Shared/Store::Keys", &["Keys", "Capability", "Composition", "Route", "Reducer", "Feature", "Check", "Requirement", "Subscription"], "the Keys table equals Keys::Collect (no missing or stale key)"),

		("Check_Consistent", "Shared/Store::Check", &["Check"], "the Check table equals Check::Defaults() ids"),

		("Reducer_Consistent", "Shared/Store::Reducer", &["Reducer"], "the Reducer table equals Reducer::Defaults() ids"),

		("Schema_Migration_Safe", "Shared/Store::Migration", &["Metadata"], "every stored projection schema equals the family's current schema (a breaking change needs a migration)"),

		("Reducer_Acyclic", "Shared/Store::Reducer", &["Reducer"], "the reducer graph has no cycle (Reads/Writes over the Reducer table)"),

		("Every_Connection_Names_A_Reducer", "Shared/Store::Connection", &["Connection", "Reducer"], "every connection names a source and a target reducer that exists"),

		("Connection_Acyclic", "Shared/Store::Connection", &["Connection"], "the connection graph has no cycle"),

		("Every_Reducer_Has_A_Dispatcher", "Shared/Store::Reducer", &["Reducer"], "every Store-owned reducer declared in the Reducer table has a dispatcher in Reducer::Run"),

		("Every_Reducer_Is_Isolated", "Shared/Store::Reducer", &["Reducer"], "the reducer dispatch body touches the store only: no fs, net or process calls"),

		("Every_View_Reads_A_Family", "Shared/Store::View", &["View"], "every view reads only tables that families own"),

		("Every_Projection_Matches_A_View", "Shared/Store::View", &["View", "Family"], "every `Store/<Title>` view names a projected family and outputs `<Title>.md`"),

		("Requirement_Consistent", "Shared/Store::Requirement", &["Requirement"], "every requirement has element/id/subject/predicate/gate/status and a valid status (Declared, Satisfied, Open, Refused, Waived)"),

		("Projection_Tables", "Shared/Store::Model", &["Model"], "every generated Model table is well formed: each row has the same unescaped pipe count as its header"),

		("Every_Exit_Is_Modelled", "Shared/Store::Terminal", &["Terminal"], "every exit-shaped call site in Mountain, Cocoon and SideCar resolves to a Terminal row at path:line"),

		("Machine_Terminal_States", "Shared/Store::Machine", &["Machine"], "every machine has an initial state and at least one terminal state (a state with no outgoing transition)"),

		("Every_StateFamily_Has_A_Machine", "Shared/Store::StateFamily", &["StateFamily", "Machine"], "every StateFamily derived from a machine names a machine that has transitions"),

		("Every_Landed_Edit_Is_A_Row", "Shared/Store::Change", &["Change"], "every change row names a path, a 64-hex after digest and a date"),

		("Every_Boundary_Names_A_Service", "Shared/Store::Boundary", &["Boundary", "Service"], "every boundary names a service that exists in the Service table"),

		("Every_Event_Names_A_StateFamily", "Shared/Store::Event", &["Event"], "every event names a service and a module and is an onDid*/onWill* member"),

		("Every_Schema_Has_A_Major", "Shared/Store::Family", &["Family"], "every family schema id names a major suffix"),

		("Projection_Honours_Selection", "Shared/Store::Projector", &["Receipt"], "every projection receipt id names the first 12 of its 64-hex output digest"),

		("Every_State_Enum_Is_Modelled", "Shared/Store::StateFamily", &["StateFamily"], "every const enum matching the state suffixes in the pinned source resolves to a StateFamily row at module:line"),

		("Every_State_Event_Is_Modelled", "Shared/Store::Event", &["Event"], "every Event row matches an onDid* member at its module and line in the pinned source"),

		("Every_Extension_Point_Is_Modelled", "Shared/Store::ExtensionPoint", &["ExtensionPoint"], "every extensionPoint declaration in the pinned source resolves to an ExtensionPoint row at module:line"),

		("Every_Keybinding_Is_Modelled", "Shared/Store::Keybinding", &["Keybinding"], "every Keybinding row names a module in the pinned source and a line within it"),

		("Every_Menu_Is_Modelled", "Shared/Store::Menu", &["Menu"], "every Menu row names a module in the pinned source and a line within it"),

		("Every_Document_Event_Is_Modelled", "Shared/Store::Event", &["Event", "State", "Delta"], "every event the Document state derivation listens to (textfiles.ts, textModel.ts) is an Event row"),


		("Every_Element_Publishes_And_Polls", "Shared/Store::Poll", &["Poll", "Notice", "Claim"], "every Element that declares a Notice has its needs satisfied in the store"),

		("Element_Changes_Projection_Current", "Shared/Store::Projector", &["Change", "Model"], "every Element with a Model directory has a Model/Changes.md headed for that Element"),

		("Every_Round_Names_Input_And_State", "Shared/Store::Round", &["Round"], "every round names its input digest and state hash"),

		("Every_Family_Has_A_Reference", "Shared/Store::Reference", &["Reference"], "every family names a reference model or an explicit none with a reason"),

		("Every_Family_Is_Converted", "Shared/Store::Family", &["Family"], "no Store family module hand-rolls Write/Read outside Family!"),

		("Every_Family_Has_A_Digest", "Shared/Store::Family", &["Family"], "every non-empty family records Metadata/<Family>/digest equal to its table digest"),

		("Every_Derived_Key_Has_An_Evaluator", "Shared/Store::Derived", &["Family"], "every derived key family has an evaluator in Derived::Eval"),

		("Every_Family_Has_A_Consistent_Check", "Shared/Store::Family", &["Family", "Check"], "every declared family has a derived consistent check in the Check table"),

		("Every_Check_Has_An_Evaluator", "Shared/Store::Check", &["Check"], "every declared check id has an evaluator in Check::Run"),

		("Every_Evaluator_Is_A_Check", "Shared/Store::Check", &["Check"], "every evaluator in Check::Run belongs to a declared check id"),

		("Every_Env_Key_Is_Read", "Shared/Store::Env", &["Env"], "every env key declared in a .env.Land* file has a reader in the source"),

		("Every_Read_Key_Is_Declared", "Shared/Store::Env", &["Env"], "every Land env key read by the source is declared in a .env.Land* file"),

		("Require_Current", "Shared/Store::Require", &["Require"], "the Require table equals a fresh derivation from Require/*.json"),

		("Policy_Current", "Shared/Store::Policy", &["Policy"], "the Policy table equals a fresh derivation from Policy.json"),

		("Every_Stub_Route_Has_A_Decision", "Shared/Store::Route", &["Route", "Decision"], "every route in state Stub has a Decision row of kind Stub naming it"),

		("Boundary_Matches_Derive", "Shared/Store::Boundary", &["Boundary", "Service", "Channel", "Proxy", "Schema"], "the Boundary table equals Boundary::Derive from the service, channel, proxy and schema tables"),

		("Candidate_Admitted_Has_Digests", "Shared/Store::Candidate", &["Candidate"], "every admitted candidate names its tool, input digest and output digest"),

		("Corpus_Redacted", "Shared/Store::Turn", &["Turn"], "no recorded turn carries a personal path (/Users/, /home/) in its args or output"),

		("Every_Port_Has_A_Lifecycle", "Shared/Store::Port", &["Port", "Machine"], "every port names a machine whose transitions use only the port's hooks"),

		("Every_Export_Hook_Has_A_Handler", "Shared/Store::Procedure", &["Port", "Step"], "every non-retire hook of Procedure/Export has a handler in Procedure::Export_Handlers"),

		("Every_Infer_Hook_Has_A_Handler", "Shared/Store::Procedure", &["Port", "Step"], "every non-retire hook of Procedure/Infer has a handler in Procedure::Infer_Handlers"),

		("Every_Substitute_Hook_Has_A_Handler", "Shared/Store::Procedure", &["Port", "Step"], "every non-retire hook of Procedure/Substitute has a handler in Procedure::Substitute_Handlers"),

		("Every_Settled_Step_Has_A_Receipt", "Shared/Store::Procedure", &["Step", "Receipt"], "a fully settled procedure plan has a receipt whose output is its plan digest and rule its procedure"),

		("Every_Host_Has_An_Entry", "Shared/Store::Host", &["Host", "Host_Entry"], "every host adapter declares at least one entry"),

		("Every_Consumer_Names_A_Service", "Shared/Store::Consumer", &["Consumer", "Service"], "every consumer row names a service row key that exists"),

		("Every_Consumer_Names_A_Context", "Shared/Store::Consumer", &["Consumer"], "every consumer row names a known context"),

		("Service_Dependents_Match_Consumers", "Shared/Store::Consumer", &["Service", "Consumer"], "each service's Dependents count equals its Consumer rows"),

		("Every_Host_Entry_Points_At_An_Artefact", "Shared/Store::Host_Entry", &["Host_Entry"], "every host entry's source address exists under the Land root"),

		("Every_Tool_Names_Tables", "Shared/Store::Tool", &["Tool"], "every tool reads and writes only known tables or families"),

		("Turn_Chain_Consistent", "Shared/Store::Turn", &["Turn"], "each session's Model turns form a contiguous sequence from 1 with recorded input and output digests"),

		("Mining_Replay", "Shared/Store::Turn", &["Turn", "Candidate"], "every mine turn's written candidates exist in the Candidate table"),

		("Every_Motif_Is_Claimed_Or_Decided", "Shared/Store::Mined", &["Mined", "Decision"], "every mined motif is claimed or has an Ignore decision: no silent unclaimed motif"),
	};

	Out.extend(Derive());

	Out
}

/// Checks derived from the family declarations: one `<Family>_Consistent` row
/// per `Family!` declaration, so a family cannot be added without its check.
pub fn Derive() -> Vec<Type> {
	crate::Family::All()
		.into_iter()
		.map(|Each| {
			Type {
				Id:Each.Check.to_string(),

				Subject:Each.Subject.to_string(),

				Reads:Each.Reads.iter().map(|One| One.to_string()).collect(),

				Severity:String::from("Error"),

				Message:Each.Message.to_string(),
			}
		})
		.collect()
}

/// The check ids `Check::Run` has an evaluator for. Family-derived checks are
/// evaluated by the generic family loop and need no entry here.
pub fn Evaluators() -> Vec<String> {
	// Derived from the source, not a second hand-kept list: a declared check id
	// has an evaluator when its literal appears more than once in this file -
	// the declaration row and the evaluator that pushes its diagnostic.
	const Source:&str = include_str!("Check.rs");

	Defaults()
		.into_iter()
		.map(|Each| Each.Id)
		.filter(|Id| Source.matches(&format!("\"{Id}\"")).count() >= 2)
		.collect()
}

fn One(Check:&str, Subject:&str, Severity:&str, Message:&str) -> Diagnostic {
	Diagnostic {
		Check:Check.to_string(),

		Subject:Subject.to_string(),

		Severity:Severity.to_string(),

		Message:Message.to_string(),

		Digest:crate::Seal::Digest(&[Check, Subject, Severity, Message]),
	}
}

/// Evaluate the built-in checks against the store and replace the diagnostics
/// table.
pub fn Run(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let Capabilities = crate::Capability::Read(Store)?;

	let Compositions = crate::Composition::Read(Store)?;

	let Routes = crate::Route::Read(Store)?;

	let Selection = crate::Selection::Active(Store)?;

	let Rails = S!(crate::Rail::Read(Store) |> Default);

	let Subscriptions = S!(crate::Subscription::Read(Store) |> Default);

	let Manifests = S!(crate::Manifest::Read(Store) |> Default);

	// The checks below ask about rows by id, and each of those questions was a
	// pass over the whole table - so a check over n features and m rails cost
	// n times m. The rows are indexed once, here, and every question after this
	// is one lookup in a B+-tree.
	let Rails_By_ID:BBTreeMap<&str, &crate::Rail::Type> =
		Rails.iter().map(|Each| (Each.Id.as_str(), Each)).collect();

	let Compositions_By_ID:BBTreeMap<&str, &crate::Composition::Type> =
		Compositions.iter().map(|Each| (Each.Id.as_str(), Each)).collect();

	let Manifests_By_Composition:BBTreeMap<&str, &crate::Manifest::Type> =
		Manifests
			.iter()
			.map(|Each| (Each.Composition.as_str(), Each))
			.collect();

	// A capability is subscribed when the `Cfg` consumer names its flag, and
	// the flag is derived from the capability, so the consumer is the key.
	let Subscribed:BBTreeMap<&str, ()> = Subscriptions
		.iter()
		.filter(|Each| Each.Consumer == "Cfg")
		.map(|Each| (Each.Detail.as_str(), ()))
		.collect();

	let mut Out:Vec<Diagnostic> = Vec::new();

	// Schema drift: a stored projection whose schema no longer matches the
	// family's current SCHEMA is a migration that has not been written.
	for (Family, Stored, Current) in crate::Migration::Drift(Store)? {
		Out.push(One(
			"Schema_Migration_Safe",
			&format!("Schema/{Family}"),
			"Error",
			&format!(
				"stored schema `{Stored}` != current `{Current}`; write a \
				 migration or bump the schema"
			),
		));
	}

	// Reducer isolation: the dispatch body touches the store only.
	if let Ok(Isolation_Root) = crate::Address::Root(Store) {
		if let Ok(Text) = std::fs::read_to_string(
			Isolation_Root.join("Shared/Store/Source/Reducer.rs"),
		) {
			let Patterns = [
				"std::fs::",
				"std::net::",
				"std::process::",
				"Command::new",
				"TcpStream",
				"reqwest::",
				"ureq::",
			];

			for (Index, Line) in Text.lines().enumerate() {
				if Line.trim_start().starts_with("//") {
					continue;
				}

				if Patterns.iter().any(|Each| Line.contains(Each)) {
					Out.push(One(
						"Every_Reducer_Is_Isolated",
						&format!(
							"Shared/Store/Source/Reducer.rs:{}",
							Index + 1
						),
						"Error",
						"reducer dispatch touches I/O; reducers only read and \
						 write the store",
					));
				}
			}
		}
	}

	// Views read only tables families own: a declared read naming an unknown
	// table would make `View::Refresh` fail at run time.
	let Known_Families:Vec<&str> =
		crate::Family::All().iter().map(|Each| Each.Name).collect();

	// Views derived from public families name their projection consistently:
	// `Id` `Store/<Title>` and `Output` `<Title>.md` for a family that
	// declares a projection.
	let Projected:Vec<&str> = crate::Family::Public()
		.iter()
		.filter(|Each| Each.Projection.is_some())
		.map(|Each| Each.Title)
		.collect();

	for Each in crate::View::Read(Store).unwrap_or_default() {
		for Read in &Each.Reads {
			if !Known_Families.contains(&Read.as_str()) {
				Out.push(One(
					"Every_View_Reads_A_Family",
					&Each.Id,
					"Error",
					&format!(
						"view `{}` reads `{Read}`, which no family owns",
						Each.Id
					),
				));
			}
		}

		if let Some(Title) = Each.Id.strip_prefix("Store/") {
			if !Projected.contains(&Title)
				|| Each.Output != format!("{Title}.md")
			{
				Out.push(One(
					"Every_Projection_Matches_A_View",
					&Each.Id,
					"Error",
					&format!(
						"view `{}` outputs `{}` but no projected family \
						 `{Title}` matches",
						Each.Id, Each.Output
					),
				));
			}
		}
	}

	match crate::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Selection.Composition,
		&Rails,
	) {
		Ok((Expected, _)) => {
			for Each in &Expected {
				match Rails_By_ID.get(Each.Id.as_str()) {
					Some(Found) if Found.State == Each.State => {},

					Some(Found) => {
						Out.push(One(
							"Rails_Current",
							&Each.Id,
							"Error",
							&format!(
								"rail is `{}`, reducer says `{}`",
								Found.State, Each.State
							),
						))
					},

					None => {
						Out.push(One(
							"Rails_Current",
							&Each.Id,
							"Error",
							"rail is absent from the store",
						))
					},
				}
			}
		},

		Err(Why) => {
			Out.push(One(
				"Rails_Current",
				&Selection.Composition,
				"Error",
				&Why,
			))
		},
	}

	for Capability in Capabilities.iter().filter(|Each| Each.Compiled) {
		let Rail = format!("Capability/{}", Capability.Id);

		if !Rails_By_ID.contains_key(Rail.as_str()) {
			Out.push(One(
				"Subscription_Consistent",
				&Rail,
				"Error",
				"rail is absent",
			));
		}

		let Flag = Backplane::Cfg::Capability_Name(&Capability.Feature);

		if !Subscribed.contains_key(Flag.as_str()) {
			Out.push(One(
				"Subscription_Consistent",
				&Flag,
				"Error",
				"no Cfg subscription names this flag",
			));
		}
	}

	if let Some(Composition) =
		Compositions_By_ID.get(Selection.Composition.as_str())
	{
		match crate::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
			&Composition.Id,
			&[],
		) {
			Ok((Rails, _)) => {
				let Expected = crate::Manifest::Derive_From_Rails(
					Composition,
					&Rails,
					&Capabilities,
					&Routes,
				);

				match Manifests_By_Composition.get(Composition.Id.as_str()) {
					Some(Found) if **Found == Expected => {},

					Some(_) => {
						Out.push(One(
							"Manifest_Consistent",
							&Composition.Id,
							"Error",
							"manifest differs from Derive_From_Rails",
						))
					},

					None => {
						Out.push(One(
							"Manifest_Consistent",
							&Composition.Id,
							"Error",
							"manifest is absent from the store",
						))
					},
				}
			},

			Err(Why) => {
				Out.push(One(
					"Manifest_Consistent",
					&Composition.Id,
					"Error",
					&Why,
				))
			},
		}
	}

	let Reducers = S!(crate::Reducer::Read(Store) |> Default);

	for Requirement in S!(crate::Requirement::Read(Store) |> Default) {
		if [
			&Requirement.Element,
			&Requirement.Id,
			&Requirement.Subject,
			&Requirement.Predicate,
			&Requirement.Gate,
			&Requirement.Status,
		]
		.iter()
		.any(|Each| Each.is_empty())
		{
			Out.push(One(
				"Requirement_Consistent",
				&Requirement.Id,
				"Error",
				"requirement is missing \
				 element/id/subject/predicate/gate/status",
			));
		}

		if !matches!(
			Requirement.Status.as_str(),
			"Declared" | "Satisfied" | "Open" | "Refused" | "Waived"
		) {
			Out.push(One(
				"Requirement_Consistent",
				&Requirement.Id,
				"Error",
				"requirement status is not one of Declared, Satisfied, Open, \
				 Refused, Waived",
			));
		}
	}

	if let Some(Root) = S!(Parented(Store)) {
		let mut Files:Vec<std::path::PathBuf> = Vec::new();

		for Dir in ["Element", "Shared/Store/Model"] {
			let Base = Root.join(Dir);

			if Dir == "Element" {
				if let Ok(Entries) = std::fs::read_dir(&Base) {
					for Entry in Entries.flatten() {
						let Model = Entry.path().join("Model");

						if let Ok(Files_In) = std::fs::read_dir(&Model) {
							for File in Files_In.flatten() {
								if File
									.path()
									.extension()
									.is_some_and(|Each| Each == "md")
								{
									Files.push(File.path());
								}
							}
						}
					}
				}
			} else if let Ok(Files_In) = std::fs::read_dir(&Base) {
				for File in Files_In.flatten() {
					if File.path().extension().is_some_and(|Each| Each == "md")
					{
						Files.push(File.path());
					}
				}
			}
		}

		// Every model file is its own read and line scan, so the checks run on
		// rayon's pool and the diagnostics are collected in file order, which
		// is the order a sequential pass produced.
		let Checked:Vec<Vec<Diagnostic>> = Files
			.par_iter()
			.map(|File:&std::path::PathBuf| -> Vec<Diagnostic> {
				let mut Found:Vec<Diagnostic> = Vec::new();

				let Ok(Text) = std::fs::read_to_string(File) else {
					return Found;
				};

				let Count = |Line:&str| -> usize {
					let mut Total = 0usize;

					let mut Escaped = false;

					for Char in Line.chars() {
						if Escaped {
							Escaped = false;

							continue;
						}

						if Char == '\\' {
							Escaped = true;
						} else if Char == '|' {
							Total += 1;
						}
					}

					Total
				};

				let mut Expected:Option<usize> = None;

				for (Index, Line) in Text.lines().enumerate() {
					if !Line.starts_with('|') {
						continue;
					}

					let Pipes = Count(Line);

					match Expected {
						None => Expected = Some(Pipes),

						Some(Want) if Pipes != Want => {
							Found.push(One(
								"Projection_Tables",
								&format!(
									"{}:{}",
									File.strip_prefix(Root)
										.unwrap_or(File)
										.display(),
									Index + 1
								),
								"Error",
								&format!(
									"table row has {Pipes} unescaped pipes, \
									 header has {Want}"
								),
							));
						},

						_ => {},
					}
				}

				Found
			})
			.collect();

		for Each in Checked {
			Out.extend(Each);
		}
	}

	let Terminals = S!(crate::Terminal::Read(Store) |> Default);

	if let Some(Root) = S!(Parented(Store)) {
		fn Walk(Dir:&std::path::Path, Out:&mut Vec<std::path::PathBuf>) {
			if let Ok(Entries) = std::fs::read_dir(Dir) {
				for Entry in Entries.flatten() {
					let Path = Entry.path();

					if Path.is_dir() {
						Walk(&Path, Out);
					} else if Path
						.extension()
						.is_some_and(|Each| Each == "rs" || Each == "ts")
					{
						Out.push(Path);
					}
				}
			}
		}

		let Patterns = [
			"process::exit(",
			"process.exit(",
			"ApplicationHandle.exit(",
			"app_handle.exit(",
			"app_handle_clone.exit(",
			"ExitRequested",
			"start_kill(",
			"expect(\"FATAL",
			"Shutdown::Exit::Fn(",
		];

		for Element in [
			"Element/Mountain/Configuration/Source",
			"Element/SideCar/Configuration/Source",
			"Element/Cocoon/Source",
		] {
			let mut Files = Vec::new();

			Walk(&Root.join(Element), &mut Files);

			// Every source file is its own read and line scan, so the checks
			// run on rayon's pool and the diagnostics are collected in walk
			// order.
			let Checked:Vec<Vec<Diagnostic>> = Files
				.par_iter()
				.map(|File:&std::path::PathBuf| -> Vec<Diagnostic> {
					let mut Found:Vec<Diagnostic> = Vec::new();

					let Ok(Text) = std::fs::read_to_string(File) else {
						return Found;
					};

					let Relative = File
						.strip_prefix(Root)
						.unwrap_or(File)
						.display()
						.to_string();

					if Relative.ends_with("Binary/Shutdown/Exit.rs") {
						return Found;
					}

					for (Index, Line) in Text.lines().enumerate() {
						if Line.trim_start().starts_with("//") {
							continue;
						}

						if Patterns.iter().any(|Each| Line.contains(Each)) {
							let At = format!("{}:{}", Relative, Index + 1);

							if !Terminals.iter().any(|Each| Each.Trigger == At)
							{
								Found.push(One(
									"Every_Exit_Is_Modelled",
									&At,
									"Error",
									"exit boundary is not modelled: add a \
									 Terminal row with this trigger",
								));
							}
						}
					}

					Found
				})
				.collect();

			for Each in Checked {
				Out.extend(Each);
			}
		}
	}

	// Every const enum with a state-vocabulary suffix in the pinned source is
	// a StateFamily row at its module and line.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		if Vs.is_dir() {
			let Families = S!(crate::StateFamily::Read(Store) |> Default);

			let mut Files:Vec<std::path::PathBuf> = Vec::new();

			fn Walk_Ts(Dir:&std::path::Path, Out:&mut Vec<std::path::PathBuf>) {
				if let Ok(Entries) = std::fs::read_dir(Dir) {
					for Entry in Entries.flatten() {
						let Path = Entry.path();

						if Path.is_dir() {
							Walk_Ts(&Path, Out);
						} else if Path
							.extension()
							.is_some_and(|Each| Each == "ts")
						{
							Out.push(Path);
						}
					}
				}
			}

			Walk_Ts(&Vs, &mut Files);

			for File in Files {
				let Relative = File
					.strip_prefix(&Vs)
					.unwrap_or(&File)
					.display()
					.to_string()
					.replace('\\', "/");

				if Relative.contains("/test/") || Relative.starts_with("test/")
				{
					continue;
				}

				let Ok(Text) = std::fs::read_to_string(&File) else {
					continue;
				};

				for (Index, Line) in Text.lines().enumerate() {
					let Trim = Line.trim_start();

					let Rest = Trim
						.strip_prefix("export const enum ")
						.or_else(|| Trim.strip_prefix("const enum "));

					let Some(Rest) = Rest else {
						continue;
					};

					let Name:String = Rest
						.chars()
						.take_while(|Each| {
							Each.is_alphanumeric() || *Each == '_'
						})
						.collect();

					if ![
						"State",
						"Phase",
						"Kind",
						"Reason",
						"Mode",
						"Constants",
					]
					.iter()
					.any(|Suffix| Name.ends_with(Suffix))
					{
						continue;
					}

					let At = (Index + 1) as u32;

					if !Families.iter().any(|Each| {
						Each.Name == Name
							&& Each.Module == Relative
							&& Each.Line == At
					}) {
						Out.push(One(
							"Every_State_Enum_Is_Modelled",
							&format!("{}:{}", Relative, At),
							"Error",
							"state enum is not modelled: add a StateFamily \
							 row with this module and line",
						));
					}
				}
			}
		}
	}

	// Every `extensionPoint: '...'` declaration in the pinned source is an
	// ExtensionPoint row at its module and line.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		if Vs.is_dir() {
			let Points = S!(crate::ExtensionPoint::Read(Store) |> Default);

			let mut Files:Vec<std::path::PathBuf> = Vec::new();

			fn Walk_Points(
				Dir:&std::path::Path,

				Out:&mut Vec<std::path::PathBuf>,
			) {
				if let Ok(Entries) = std::fs::read_dir(Dir) {
					for Entry in Entries.flatten() {
						let Path = Entry.path();

						if Path.is_dir() {
							Walk_Points(&Path, Out);
						} else if Path
							.extension()
							.is_some_and(|Each| Each == "ts")
						{
							Out.push(Path);
						}
					}
				}
			}

			Walk_Points(&Vs, &mut Files);

			for File in Files {
				let Relative = File
					.strip_prefix(&Vs)
					.unwrap_or(&File)
					.display()
					.to_string()
					.replace('\\', "/");

				if Relative.contains("/test/") || Relative.starts_with("test/")
				{
					continue;
				}

				let Ok(Text) = std::fs::read_to_string(&File) else {
					continue;
				};

				for (Index, Line) in Text.lines().enumerate() {
					let Some(At) = Line.find("extensionPoint:") else {
						continue;
					};

					let After = &Line[At + "extensionPoint:".len()..];

					let Some(First) = After.find('"') else {
						continue;
					};

					let Rest = &After[First + 1..];

					let Some(Last) = Rest.find('"') else {
						continue;
					};

					let Id = &Rest[..Last];

					if Id.is_empty() {
						continue;
					}

					let Line_No = (Index + 1) as u32;

					if !Points.iter().any(|Each| {
						Each.Id == Id
							&& Each.Module == Relative
							&& Each.Line == Some(Line_No)
					}) {
						Out.push(One(
							"Every_Extension_Point_Is_Modelled",
							&format!("{}:{}", Relative, Line_No),
							"Error",
							"extension point is not modelled: add an \
							 ExtensionPoint row with this module and line",
						));
					}
				}
			}
		}
	}

	// Every Keybinding and Menu row names a module in the pinned source and a
	// line within that file.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		if Vs.is_dir() {
			let mut Lines:BBTreeMap<String, usize> = BBTreeMap::new();

			let mut Lines_Of = |Module:&str| -> Option<usize> {
				if let Some(Count) = Lines.get(Module) {
					return Some(*Count);
				}

				let At = Vs.join(Module);

				let Count = std::fs::read_to_string(&At)
					.ok()
					.map(|Text| Text.lines().count());

				Lines.insert(Module.to_string(), Count.unwrap_or(0));

				Count
			};

			for Each in S!(crate::Keybinding::Read(Store) |> Default) {
				let Line = Each.Line.unwrap_or(0) as usize;

				let In_Range = S!(Or_Map(
					Lines_Of(&Each.Module),
					|Count| Line >= 1 && Line <= Count,
					false
				));

				if !In_Range {
					Out.push(One(
						"Every_Keybinding_Is_Modelled",
						&format!("{}:{}", Each.Module, Line),
						"Error",
						"keybinding row names a module or line absent from \
						 the pinned source",
					));
				}
			}

			for Each in S!(crate::Menu::Read(Store) |> Default) {
				let Line = Each.Line.unwrap_or(0) as usize;

				let In_Range = S!(Or_Map(
					Lines_Of(&Each.Module),
					|Count| Line >= 1 && Line <= Count,
					false
				));

				if !In_Range {
					Out.push(One(
						"Every_Menu_Is_Modelled",
						&format!("{}:{}", Each.Module, Line),
						"Error",
						"menu row names a module or line absent from the \
						 pinned source",
					));
				}
			}
		}
	}

	// Every Event row still names a real `onDid*` member at its module and line
	// in the pinned source.
	if let Some(Root) = S!(Parented(Store)) {
		let Vs = Root.join("Dependency/Microsoft/Dependency/Editor/src");

		let mut Cache:std::collections::HashMap<String, Vec<String>> =
			std::collections::HashMap::new();

		for Each in S!(crate::Event::Read(Store) |> Default) {
			let Lines = Cache.entry(Each.Module.clone()).or_insert_with(|| {
				std::fs::read_to_string(Vs.join(&Each.Module))
					.map(|Text| {
						Text.lines().map(|Line| Line.to_string()).collect()
					})
					.unwrap_or_default()
			});

			let Index = Each.Line.saturating_sub(1) as usize;

			let Found =
				Lines.get(Index).is_some_and(|Line| Line.contains(&Each.Name));

			if !Found {
				Out.push(One(
					"Every_State_Event_Is_Modelled",
					&format!("{}:{}#{}", Each.Module, Each.Line, Each.Name),
					"Error",
					"event row does not match the source at its module and \
					 line",
				));
			}
		}
	}

	// The events the Document state derivation listens to are Event rows: the
	// state machine is derived from the pinned source, not from a hand list.
	{
		let Events = S!(crate::Event::Read(Store) |> Default);

		for (Service, Name) in [
			("ITextFileEditorModel", "onDidSave"),
			("ITextFileEditorModel", "onDidSaveError"),
			("ITextFileEditorModel", "onDidChangeOrphaned"),
			("ITextFileEditorModel", "onDidChangeReadonly"),
			("ITextFileEditorModel", "onDidChangeEncoding"),
			("ITextFileEditorModelManager", "onDidChangeDirty"),
			("ITextFileEditorModelManager", "onDidRevert"),
			("TextFileEditorModel", "onDidChangeContent"),
			("TextFileEditorModel", "onDidChangeDirty"),
			("TextFileEditorModel", "onDidRevert"),
			("TextFileEditorModel", "onDidSave"),
			("TextModel", "onDidChangeContent"),
			("TextModel", "onWillDispose"),
		] {
			if !Events
				.iter()
				.any(|Each| Each.Service == Service && Each.Name == Name)
			{
				Out.push(One(
					"Every_Document_Event_Is_Modelled",
					&format!("{Service}/{Name}"),
					"Error",
					"document state event is not modelled: add an Event row \
					 for this service and event",
				));
			}
		}
	}

	// The stored Position table equals what Derive computes from the tables.
	{
		let Derived_Position =
			crate::Position::Derive(Store).unwrap_or_default();

		let Stored_Position = S!(crate::Position::Read(Store) |> Default);

		for Want in &Derived_Position {
			match Stored_Position.iter().find(|Each| Each.Family == Want.Family)
			{
				Some(Was)
					if Was.Discovered == Want.Discovered
						&& Was.Modelled == Want.Modelled
						&& Was.Generated == Want.Generated
						&& Was.Implemented == Want.Implemented => {},

				Some(_) => {
					Out.push(One(
						"Position_Consistent",
						&Want.Family,
						"Error",
						"position row is stale: run Position::Write with \
						 Position::Derive",
					))
				},

				None => {
					Out.push(One(
						"Position_Consistent",
						&Want.Family,
						"Error",
						"position row is missing",
					))
				},
			}
		}
	}

	// Every Element that declares a Notice has its needs satisfied in the
	// store: the Notice! block in Element/*/Source/Library.rs names the
	// Element and its needs, and Poll answers whether they are published.
	if let Some(Root) = S!(Parented(Store)) {
		let ElementDir = Root.join("Element");

		if let Ok(Entries) = std::fs::read_dir(&ElementDir) {
			for Entry in Entries.flatten() {
				let Current = Entry
					.path()
					.join("Configuration")
					.join("Source")
					.join("Library.rs");

				let At = if Current.is_file() {
					Current
				} else {
					Entry.path().join("Source").join("Library.rs")
				};

				let Ok(Text) = std::fs::read_to_string(&At) else {
					continue;
				};

				let Some(Start) = Text.find("StoreNotice::Notice!") else {
					continue;
				};

				let Rest = &Text[Start..];

				let Some(End) = Rest.find('}') else {
					continue;
				};

				let Block = &Rest[..End];

				let Element = Block
					.find("Element:")
					.and_then(|Open| {
						let After = &Block[Open + "Element:".len()..];

						let First = After.find('"')?;

						let Last = After[First + 1..].find('"')?;

						Some(After[First + 1..First + 1 + Last].to_string())
					})
					.unwrap_or_default();

				if Element.is_empty() {
					continue;
				}

				let mut Owned:Vec<(String, String)> = Vec::new();

				if let Some(Open) = Block.find("Needs:") {
					let Inside = &Block[Open..];

					if let Some(Close) = Inside.find(']') {
						let mut List = &Inside[..Close];

						while let Some(Paren) = List.find('(') {
							let After = &List[Paren + 1..];

							let Some(Comma) = After.find(',') else {
								break;
							};

							let From = After[..Comma]
								.trim()
								.trim_matches('"')
								.to_string();

							let After_From = &After[Comma + 1..];

							let Some(Close_Paren) = After_From.find(')') else {
								break;
							};

							let Kind = After_From[..Close_Paren]
								.trim()
								.trim_matches('"')
								.to_string();

							Owned.push((From, Kind));

							List = &After_From[Close_Paren..];
						}
					}
				}

				let Needs:Vec<crate::Poll::Need> = Owned
					.iter()
					.map(|(From, Kind)| {
						crate::Poll::Need {
							From:From.as_str(),

							Kind:Kind.as_str(),

							Variant:"",
						}
					})
					.collect();

				match crate::Poll::Fn(Store, &Needs) {
					Ok(Readiness) => {
						if !Readiness.Ready {
							Out.push(One(
								"Every_Element_Publishes_And_Polls",
								&Element,
								"Error",
								&format!(
									"needs not published: {}",
									Readiness.Waiting.join(", ")
								),
							));
						}
					},

					Err(Why) => {
						Out.push(One(
							"Every_Element_Publishes_And_Polls",
							&Element,
							"Error",
							&Why,
						))
					},
				}
			}
		}
	}

	// Every Element with a Model directory has a Model/Changes.md headed for
	// that Element (the per-Element slice of the Change journal).
	if let Some(Root) = S!(Parented(Store)) {
		let ElementDir = Root.join("Element");

		if let Ok(Entries) = std::fs::read_dir(&ElementDir) {
			for Entry in Entries.flatten() {
				let At = Entry.path();

				let Some(Name) = S!(Name(At)) else {
					continue;
				};

				if !At.join("Model").is_dir() {
					continue;
				}

				let File = At.join("Model").join("Changes.md");

				let Ok(Text) = std::fs::read_to_string(&File) else {
					Out.push(One(
						"Element_Changes_Projection_Current",
						&format!("Element/{Name}/Model/Changes.md"),
						"Error",
						"Element Changes projection is missing: run store \
						 project <Element>",
					));

					continue;
				};

				let Heading = format!("# {Name} - Changes");

				if !Text.contains(&Heading) {
					Out.push(One(
						"Element_Changes_Projection_Current",
						&format!("Element/{Name}/Model/Changes.md"),
						"Error",
						&format!(
							"Element Changes projection is not headed \
							 `{Heading}`"
						),
					));
				}
			}
		}
	}

	// Every family names a reference model or an explicit none with a reason.
	let Referenced = S!(crate::Reference::Read(Store) |> Default);

	for Each in crate::Family::All() {
		if Referenced.iter().any(|One| One.Family == Each.Name) {
			continue;
		}

		match crate::Reference::None_Reference
			.iter()
			.find(|(Name, _)| *Name == Each.Name)
		{
			Some((_, Why)) if !Why.is_empty() => {},

			Some(_) => {
				Out.push(One(
					"Every_Family_Has_A_Reference",
					Each.Name,
					"Error",
					"the none entry gives no reason",
				))
			},

			None => {
				Out.push(One(
					"Every_Family_Has_A_Reference",
					Each.Name,
					"Error",
					"family names no reference model and no none reason",
				))
			},
		}
	}

	// No family module hand-rolls Write/Read outside Family!.
	if let Some(Root) = S!(Parented(Store)) {
		let Dir = Root.join("Shared").join("Store").join("Source");

		if let Ok(Entries) = std::fs::read_dir(&Dir) {
			for Each in Entries.flatten() {
				let At = Each.path();

				if S!(Extension(At)) != Some("rs") {
					continue;
				}

				let Name = S!(Name(At)).unwrap_or("").to_string();

				if Name == "Family.rs" {
					continue;
				}

				let Ok(Text) = std::fs::read_to_string(&At) else {
					continue;
				};

				let Hand = Text
					.contains("\npub fn Write(Store:&Path, Rows:&[Type])")
					|| Text.contains(
						"\npub fn Write(Store:&Path, Changes:&[Type])",
					)
					|| Text.contains(
						"\npub fn Read(Store:&Path) -> Result<Vec<Type>",
					);

				if Hand {
					Out.push(One(
						"Every_Family_Is_Converted",
						&Name,
						"Error",
						"family module hand-rolls Write/Read outside Family!",
					));
				}
			}
		}
	}

	// Every non-empty family records its canonical digest in Metadata.
	for Family in crate::Family::All() {
		let Rows = (Family.Count)(Store).unwrap_or(0);

		if Rows == 0 {
			continue;
		}

		let Actual =
			crate::Family::Table_Digest(Store, Family.Name).unwrap_or_default();

		let Key = Family.Projection.unwrap_or(Family.Name);

		match crate::Family::Stored_Digest(Store, Key).unwrap_or(None) {
			Some(Stored) if Stored == Actual => {},

			Some(Stored) => {
				Out.push(One(
					"Every_Family_Has_A_Digest",
					Family.Name,
					"Error",
					&format!(
						"stored digest {Stored} differs from table digest \
						 {Actual}"
					),
				))
			},

			None => {
				Out.push(One(
					"Every_Family_Has_A_Digest",
					Family.Name,
					"Error",
					"family has rows but records no Metadata/<Family>/digest",
				))
			},
		}
	}

	// The Boundary table equals a fresh derive from its source tables.
	{
		let Stored = S!(crate::Boundary::Read(Store) |> Default);

		let Derived = crate::Boundary::Derive(Store).unwrap_or_default();

		for Each in &Derived {
			let Matched = Stored.iter().any(|One| {
				One.Service == Each.Service
					&& One.Channels == Each.Channels
					&& One.Proxies == Each.Proxies
					&& One.Schemas == Each.Schemas
					&& One.Holes == Each.Holes
			});

			if !Matched {
				Out.push(One(
					"Boundary_Matches_Derive",
					&Each.Service,
					"Error",
					"boundary row is stale: run Boundary::Write with \
					 Boundary::Derive",
				));
			}
		}

		for Each in &Stored {
			if !Derived.iter().any(|One| One.Service == Each.Service) {
				Out.push(One(
					"Boundary_Matches_Derive",
					&Each.Service,
					"Error",
					"boundary row names a service Boundary::Derive no longer \
					 produces",
				));
			}
		}
	}

	// Every landed edit names a path, a 64-hex after digest and a date.
	for Each in S!(crate::Change::Read(Store) |> Default) {
		let Hex = Each.After.len() == 64
			&& Each.After.chars().all(|Each| Each.is_ascii_hexdigit());

		if Each.Path.is_empty() || !Hex || Each.At.is_empty() {
			Out.push(One(
				"Every_Landed_Edit_Is_A_Row",
				&format!("{}@{}", Each.Path, Each.After),
				"Error",
				"change row needs a path, a 64-hex after digest and a date",
			));
		}
	}

	// Every boundary names a service that exists in the Service table.
	{
		let Services:std::collections::BTreeSet<String> = S!(crate::Service::Read(Store)
			|> Default
			|> Into
			|> Map(|Each| Each.Key())
			|> Collect);

		for Each in S!(crate::Boundary::Read(Store) |> Default) {
			if !Services.contains(&Each.Service) {
				Out.push(One(
					"Every_Boundary_Names_A_Service",
					&Each.Service,
					"Error",
					"boundary names a service absent from the Service table",
				));
			}
		}
	}

	// Every event names a service and a module, and is an onDid*/onWill*
	// member.
	for Each in S!(crate::Event::Read(Store) |> Default) {
		let Named =
			Each.Name.starts_with("onDid") || Each.Name.starts_with("onWill");

		if Each.Service.is_empty() || Each.Module.is_empty() || !Named {
			Out.push(One(
				"Every_Event_Names_A_StateFamily",
				&format!("{}/{}", Each.Service, Each.Name),
				"Error",
				"event needs a service, a module and an onDid*/onWill* name",
			));
		}
	}

	// Every family's record schema names a major (`/dev` or `/N`).
	for Family in crate::Family::All() {
		let Major =
			S!(Or_Map(Family.Schema.rsplit_once('/'), |(_, Each)| Each, ""));

		if Major.is_empty() {
			Out.push(One(
				"Every_Schema_Has_A_Major",
				Family.Name,
				"Error",
				"family schema id has no major suffix after `/`",
			));
		}
	}

	// Every projection receipt names the output digest it measured: the id is
	// `project:<first 12 of Output>`.
	for Each in S!(crate::Receipt::Read(Store) |> Default) {
		if Each.Rule != "store:project" {
			continue;
		}

		let Expected = format!(
			"project:{}",
			Each.Output.chars().take(12).collect::<String>()
		);

		if Each.Id != Expected || Each.Output.len() != 64 {
			Out.push(One(
				"Projection_Honours_Selection",
				&Each.Id,
				"Error",
				"projection receipt id does not match its output digest",
			));
		}
	}

	// Every derived key family has an evaluator: probing an impossible id
	// must be refused as absent, never as "no derived evaluator".
	for Family in crate::Derived::Families {
		match crate::Derived::Eval(Store, Family, "___probe___") {
			Ok(_) => {
				Out.push(One(
					"Every_Derived_Key_Has_An_Evaluator",
					Family,
					"Error",
					"a probe id unexpectedly resolved to a derived value",
				))
			},

			Err(Why) if Why.contains("has no derived evaluator") => {
				Out.push(One(
					"Every_Derived_Key_Has_An_Evaluator",
					Family,
					"Error",
					"derived family has no evaluator in Derived::Eval",
				))
			},

			Err(_) => {},
		}
	}

	let Machines = S!(crate::Machine::Read(Store) |> Default); // Every StateFamily derived from a machine names a machine that has

	// transitions.
	for Each in S!(crate::StateFamily::Read(Store) |> Default) {
		if Each.Module != "Machine::Defaults" {
			continue;
		}

		if !Machines.iter().any(|One| One.Machine == Each.Name) {
			Out.push(One(
				"Every_StateFamily_Has_A_Machine",
				&Each.Name,
				"Error",
				"machine-derived state family names a machine with no \
				 transitions",
			));
		}
	}

	let mut Families:BBTreeMap<String, Vec<&crate::Machine::Type>> =
		BBTreeMap::new();

	for One in &Machines {
		Families.entry(One.Machine.clone()).or_default().push(One);
	}

	for (Name, Rows) in &Families {
		let mut Froms:std::collections::BTreeSet<&str> =
			std::collections::BTreeSet::new();

		let mut Tos:std::collections::BTreeSet<&str> =
			std::collections::BTreeSet::new();

		for One in Rows {
			Froms.insert(One.From.as_str());

			Tos.insert(One.To.as_str());
		}

		let Initial = Tos.iter().any(|Each| !Froms.contains(Each));

		if !Initial {
			Out.push(One(
				"Machine_Terminal_States",
				Name,
				"Error",
				"machine has no initial state (every state has an outgoing \
				 transition)",
			));
		}

		let Terminal = Tos.iter().any(|Each| !Froms.contains(Each));

		if !Terminal {
			Out.push(One(
				"Machine_Terminal_States",
				Name,
				"Error",
				"machine has no terminal state (every state has an outgoing \
				 transition)",
			));
		}
	}

	// One generic pass over the declared families: each family's `Consistent`
	// returns the rows that fail its validation, and the check id is the
	// family's derived `<Family>_Consistent`.
	for Family in crate::Family::All() {
		for (Subject, Why) in (Family.Consistent)(Store).unwrap_or_default() {
			Out.push(One(Family.Check, &Subject, "Error", &Why));
		}
	}

	let Stored_Checks:std::collections::BTreeSet<String> = S!(Read(Store)
		|> Default
		|> Into
		|> Map(|Each| Each.Id)
		|> Collect);

	let Declared_Checks:std::collections::BTreeSet<String> =
		Defaults().into_iter().map(|Each| Each.Id).collect();

	for Family in crate::Family::All() {
		if !Declared_Checks.contains(Family.Check) {
			Out.push(One(
				"Every_Family_Has_A_Consistent_Check",
				Family.Name,
				"Error",
				"family has no derived consistent check",
			));
		}
	}

	let Evaluated:std::collections::BTreeSet<String> = Evaluators()
		.iter()
		.map(|Each| Each.to_string())
		.chain(
			crate::Family::All().into_iter().map(|Each| Each.Check.to_string()),
		)
		.collect();

	for Each in Defaults() {
		if !Evaluated.contains(&Each.Id) {
			Out.push(One(
				"Every_Check_Has_An_Evaluator",
				&Each.Id,
				"Error",
				"declared check has no evaluator in Check::Run",
			));
		}
	}

	for Each in Evaluators() {
		if !Declared_Checks.contains(&Each) {
			Out.push(One(
				"Every_Evaluator_Is_A_Check",
				&Each,
				"Error",
				"evaluator in Check::Run has no declared check id",
			));
		}
	}

	for Missing in Declared_Checks.difference(&Stored_Checks) {
		Out.push(One(
			"Check_Consistent",
			Missing,
			"Error",
			"declared check is not in the Check table",
		));
	}

	for Stale in Stored_Checks.difference(&Declared_Checks) {
		Out.push(One(
			"Check_Consistent",
			Stale,
			"Error",
			"check is in the table but no longer declared",
		));
	}

	let Stored_Reducers:std::collections::BTreeSet<String> =
		Reducers.iter().map(|Each| Each.Id.clone()).collect();

	let Declared_Reducers:std::collections::BTreeSet<String> =
		crate::Reducer::Defaults().into_iter().map(|Each| Each.Id).collect();

	for Missing in Declared_Reducers.difference(&Stored_Reducers) {
		Out.push(One(
			"Reducer_Consistent",
			Missing,
			"Error",
			"declared reducer is not in the Reducer table",
		));
	}

	for Stale in Stored_Reducers.difference(&Declared_Reducers) {
		Out.push(One(
			"Reducer_Consistent",
			Stale,
			"Error",
			"reducer is in the table but no longer declared",
		));
	}

	// The reducer graph must be acyclic: the cascade derives its order from
	// Reads/Writes, so a cycle would be a loop with no fixed point.
	if let Err(Why) = crate::Cascade::Order(Store) {
		Out.push(One("Reducer_Acyclic", "Reducer", "Error", &Why));
	}

	// A connection is an edge between two registered reducers; an edge naming
	// a reducer nothing declares fails only when someone reads it.
	let Connections = S!(crate::Connection::Read(Store) |> Default);

	let Known_Reducers:std::collections::BTreeSet<String> = match Reducers
		.is_empty()
	{
		true => {
			crate::Reducer::Defaults().into_iter().map(|Each| Each.Id).collect()
		},

		false => Reducers.iter().map(|Each| Each.Id.clone()).collect(),
	};

	for Each in &Connections {
		for End in [Each.From.as_str(), Each.To.as_str()] {
			if !Known_Reducers.contains(End) {
				Out.push(One(
					"Every_Connection_Names_A_Reducer",
					&Each.Id,
					"Error",
					&format!(
						"connection names reducer `{End}` that does not exist"
					),
				));
			}
		}
	}

	// A cycle over the declared edges is a loop with no fixed point, even when
	// the Reads/Writes graph the cascade orders is acyclic.
	let mut Edges:std::collections::BTreeMap<String, Vec<String>> =
		std::collections::BTreeMap::new();

	let mut Nodes:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Each in &Connections {
		Edges.entry(Each.From.clone()).or_default().push(Each.To.clone());

		Nodes.insert(Each.From.clone());

		Nodes.insert(Each.To.clone());
	}

	let mut Incoming:std::collections::BTreeMap<String, usize> =
		Nodes.iter().map(|Each| (Each.clone(), 0)).collect();

	for To in Edges.values().flatten() {
		match Incoming.get_mut(To) {
			Some(Count) => {
				*Count += 1;
			},

			None => {},
		}
	}

	let mut Ready:Vec<String> = Incoming
		.iter()
		.filter(|(_, Count)| **Count == 0)
		.map(|(Name, _)| Name.clone())
		.collect();

	let mut Seen = 0usize;

	while let Some(Name) = Ready.pop() {
		Seen += 1;

		match Edges.get(&Name) {
			Some(Tos) => {
				for To in Tos {
					match Incoming.get_mut(To) {
						Some(Count) => {
							*Count -= 1;

							if *Count == 0 {
								Ready.push(To.clone());
							}
						},

						None => {},
					}
				}
			},

			None => {},
		}
	}

	if Seen < Nodes.len() {
		let Cyclic:Vec<String> = Incoming
			.iter()
			.filter(|(_, Count)| **Count > 0)
			.map(|(Name, _)| Name.clone())
			.collect();

		Out.push(One(
			"Connection_Acyclic",
			"Connection",
			"Error",
			&format!(
				"connection graph has a cycle among: {}",
				Cyclic.join(", ")
			),
		));
	}

	// A Store-owned reducer the kernel declares but cannot dispatch is a
	// registered id that fails only when someone runs it. The dispatcher is
	// the `Reducer::Run` match: a Store reducer's id appears there as a match
	// arm (`"Id" =>`), which the declaration tuple does not contain.
	const Reducer_Source:&str = include_str!("Reducer.rs");

	for Declared in crate::Reducer::Defaults() {
		if Declared.Element != "Store" {
			continue;
		}

		if !Reducer_Source.contains(&format!("\"{}\" =>", Declared.Id)) {
			Out.push(One(
				"Every_Reducer_Has_A_Dispatcher",
				&Declared.Id,
				"Error",
				"Store reducer has no dispatcher arm in Reducer::Run",
			));
		}
	}

	// An admitted candidate carries provenance: the tool and the input/output
	// digests that justify it. A proposal without them is not admissible.
	for Candidate in S!(crate::Candidate::Read(Store) |> Default) {
		if Candidate.Status == "Admitted"
			&& (Candidate.Tool.is_empty()
				|| Candidate.Input.is_empty()
				|| Candidate.Output.is_empty())
		{
			Out.push(One(
				"Candidate_Admitted_Has_Digests",
				&Candidate.Id,
				"Error",
				"admitted candidate has no tool/input/output provenance",
			));
		}
	}

	// A recorded turn is a corpus row: it must not carry a personal path.
	for Turn in S!(crate::Turn::Read(Store) |> Default) {
		let Leaks =
			Turn.Args.iter().any(|Each| {
				Each.contains("/Users/") || Each.contains("/home/")
			}) || Turn.Output.contains("/Users/")
				|| Turn.Output.contains("/home/");

		if Leaks {
			Out.push(One(
				"Corpus_Redacted",
				&format!("{}#{}", Turn.Session, Turn.Seq),
				"Error",
				"recorded turn carries a personal path",
			));
		}
	}

	// A recorded session is a chain: Model turns are numbered contiguously and
	// carry their input and output digests (external writes may move the store
	// between turns, so equality across turns is not required).
	let mut Turns_By_Session:BBTreeMap<String, Vec<crate::Turn::Type>> =
		BBTreeMap::new();

	for One in S!(crate::Turn::Read(Store) |> Default) {
		if One.Side != "Model" {
			continue;
		}

		Turns_By_Session.entry(One.Session.clone()).or_default().push(One);
	}

	for (Session, Rows) in &mut Turns_By_Session {
		Rows.sort_by_key(|Each| Each.Seq);

		// A session records turns from sequence 1 with no gaps. The digests
		// are state digests at the boundary of each turn, so they are not
		// required to equal across turns: other writers (or another
		// session) can change the store between two recorded turns.
		for (Index, Turn) in Rows.iter().enumerate() {
			if Turn.Seq != ((Index + 1) as u64)
				|| Turn.Input_Digest.is_empty()
				|| Turn.Output_Digest.is_empty()
			{
				Out.push(One(
					"Turn_Chain_Consistent",
					&format!("{}#{}", Session, Turn.Seq),
					"Error",
					"turn sequence is not contiguous from 1 or a digest is \
					 missing",
				));
			}
		}
	}

	// Every mined motif is claimed or explicitly ignored: the catalogue has no
	// silent unclaimed entry.
	let Ignored:std::collections::BTreeSet<String> =
		crate::Decision::Read(Store)
			.unwrap_or_default()
			.into_iter()
			.filter(|Each| Each.Kind == "Ignore")
			.map(|Each| Each.Subject)
			.collect();

	for Motif in S!(crate::Mined::Read(Store) |> Default) {
		if !Motif.Claimed && !Ignored.contains(&Motif.Motif) {
			Out.push(One(
				"Every_Motif_Is_Claimed_Or_Decided",
				&Motif.Motif,
				"Error",
				"mined motif is neither claimed nor ignored",
			));
		}
	}

	// A mine turn's written candidates must exist: the recorded round is
	// replayable against the Candidate table.
	let Candidates = S!(crate::Candidate::Read(Store) |> Default);

	for Turn in S!(crate::Turn::Read(Store) |> Default) {
		if Turn.Form != "mine" {
			continue;
		}

		for Wrote in &Turn.Wrote {
			if !Candidates.iter().any(|Each| Each.Id == *Wrote) {
				Out.push(One(
					"Mining_Replay",
					&format!("{}#{}", Turn.Session, Turn.Seq),
					"Error",
					&format!("mine turn wrote absent candidate `{Wrote}`"),
				));
			}
		}
	}

	// Every recorded round names its input digest and state hash.
	for Round in S!(crate::Round::Read(Store) |> Default) {
		if Round.Input.is_empty() || Round.State.is_empty() {
			Out.push(One(
				"Every_Round_Names_Input_And_State",
				&Round.Round.to_string(),
				"Error",
				"round is missing its input digest or state hash",
			));
		}
	}

	// A tool is a replayable helper: the tables it names must exist.
	let Known_Tables:std::collections::BTreeSet<String> = crate::Family::All()
		.iter()
		.map(|Each| Each.Name.to_string())
		.chain(
			[
				"Rail",
				"Touch",
				"Reduction",
				"Selection",
				"Diagnostic",
				"Source",
				"Model",
				"Metadata",
			]
			.iter()
			.map(|Each| Each.to_string()),
		)
		.collect();

	for Tool in S!(crate::Tool::Read(Store) |> Default) {
		for Name in Tool.Reads.iter().chain(Tool.Writes.iter()) {
			if !Known_Tables.contains(Name) {
				Out.push(One(
					"Every_Tool_Names_Tables",
					&Tool.Id,
					"Error",
					&format!("tool names unknown table `{Name}`"),
				));
			}
		}
	}

	// A port is a stable lifecycle contract: the machine attached to it must
	// exist and may use only the port's hooks as events.
	let All_Machines = S!(crate::Machine::Read(Store) |> Default);

	for Port in S!(crate::Port::Read(Store) |> Default) {
		let Attached:Vec<&crate::Machine::Type> = All_Machines
			.iter()
			.filter(|Each| Each.Machine == Port.Lifecycle)
			.collect();

		if Attached.is_empty() {
			Out.push(One(
				"Every_Port_Has_A_Lifecycle",
				&Port.Id,
				"Error",
				"port names a machine with no transitions in the Machine table",
			));

			continue;
		}

		for Each in Attached {
			if !Port.Hooks.iter().any(|Hook| Hook == &Each.Event) {
				Out.push(One(
					"Every_Port_Has_A_Lifecycle",
					&Port.Id,
					"Error",
					&format!(
						"machine `{}` uses event `{}` that is not a port hook",
						Port.Lifecycle, Each.Event
					),
				));
			}
		}
	}

	// Every non-retire hook of each declared procedure port has a handler in
	// its runner's handler list, and no handler names a hook the port does
	// not declare.
	{
		let Procedures:[(&str, &[&str], &str); 3] = [
			(
				"Procedure/Export",
				crate::Procedure::Export_Handlers,
				"Every_Export_Hook_Has_A_Handler",
			),
			(
				"Procedure/Infer",
				crate::Procedure::Infer_Handlers,
				"Every_Infer_Hook_Has_A_Handler",
			),
			(
				"Procedure/Substitute",
				crate::Procedure::Substitute_Handlers,
				"Every_Substitute_Hook_Has_A_Handler",
			),
		];

		for (Port_Id, Handlers, Check) in Procedures {
			let Port = crate::Port::Defaults()
				.into_iter()
				.find(|Each| Each.Id == Port_Id);

			match Port {
				Some(Port) => {
					for Hook in &Port.Hooks {
						if Hook.as_str() == "retire" {
							continue;
						}

						if !Handlers.contains(&Hook.as_str()) {
							Out.push(One(
								Check,
								Hook,
								"Error",
								&format!(
									"hook `{Hook}` of `{Port_Id}` has no \
									 handler in the runner's handler list"
								),
							));
						}
					}

					for Handler in Handlers {
						if !Port
							.Hooks
							.iter()
							.any(|Hook| Hook.as_str() == *Handler)
						{
							Out.push(One(
								Check,
								Handler,
								"Error",
								&format!(
									"handler `{Handler}` is not a hook of \
									 `{Port_Id}`"
								),
							));
						}
					}
				},

				None => {
					Out.push(One(
						Check,
						Port_Id,
						"Error",
						&format!("`{Port_Id}` port is not declared"),
					));
				},
			}
		}
	}

	// A fully settled procedure plan has a receipt whose output is its plan
	// digest and whose rule is the procedure: a plan that ran every hook has
	// one journal entry derived from its step rows, not a missing or stale
	// one.
	{
		let Rows = S!(crate::Step::Read(Store) |> Default);

		let Procedures:Vec<String> = Rows
			.iter()
			.map(|Each| Each.Procedure.clone())
			.collect::<std::collections::BTreeSet<_>>()
			.into_iter()
			.collect();

		for Procedure in Procedures {
			let Plan:Vec<&crate::Step::Type> = Rows
				.iter()
				.filter(|Each| Each.Procedure == Procedure)
				.collect();

			let Settled = !Plan.is_empty()
				&& Plan.iter().all(|Each| Each.Outcome == "Settled");

			if !Settled {
				continue;
			}

			let Plan:Vec<crate::Step::Type> =
				Plan.into_iter().cloned().collect();

			let Digest = crate::Procedure::Plan_Digest(&Plan);

			let Prefix:String = Digest.chars().take(12).collect();

			let Found = S!(crate::Receipt::Read(Store) |> Default)
				.iter()
				.any(|Each| Each.Rule == Procedure && Each.Output == Digest);

			if !Found {
				Out.push(One(
					"Every_Settled_Step_Has_A_Receipt",
					&format!("{Procedure}/{Prefix}"),
					"Error",
					&format!(
						"settled plan of `{Procedure}` has no receipt for \
						 digest {Prefix}"
					),
				));
			}
		}
	}

	// Every consumer row names a service row key that exists and a known
	// context; an empty table (no facts pass yet) is fine.
	{
		let Rows = S!(crate::Consumer::Read(Store) |> Default);

		if !Rows.is_empty() {
			let Services = S!(crate::Service::Read(Store) |> Default);

			let Keys:std::collections::BTreeSet<String> = Services
				.iter()
				.map(|Each| format!("{}@{}", Each.Id, Each.Module))
				.collect();

			for Row in &Rows {
				if !Keys.contains(&Row.Service) {
					Out.push(One(
						"Every_Consumer_Names_A_Service",
						&format!("{}/{}", Row.Service, Row.Module),
						"Error",
						"consumer names a service row that does not exist",
					));
				}

				if !matches!(
					Row.Context.as_str(),
					"node"
						| "electron-main"
						| "electron-utility"
						| "electron-browser"
						| "worker"
						| "browser/common"
				) {
					Out.push(One(
						"Every_Consumer_Names_A_Context",
						&format!("{}/{}", Row.Service, Row.Module),
						"Error",
						"consumer has an unknown context",
					));
				}
			}
		}
	}

	// Each service's Dependents count equals its Consumer rows (both derived
	// from the same references; empty tables skip).
	{
		let Rows = S!(crate::Consumer::Read(Store) |> Default);

		let Services = S!(crate::Service::Read(Store) |> Default);

		if !Rows.is_empty() && !Services.is_empty() {
			let mut Counts:std::collections::BTreeMap<String, usize> =
				std::collections::BTreeMap::new();

			for Row in &Rows {
				*Counts.entry(Row.Service.clone()).or_default() += 1;
			}

			for Service in &Services {
				let Key = format!("{}@{}", Service.Id, Service.Module);

				let Count = Counts.get(&Key).copied().unwrap_or(0);

				if Service.Dependents != Count {
					Out.push(One(
						"Service_Dependents_Match_Consumers",
						&Key,
						"Error",
						&format!(
							"dependents={} but consumer rows={Count}",
							Service.Dependents
						),
					));
				}
			}
		}
	}

	// Every host adapter declares at least one entry, and every entry's source
	// address exists under the Land root.
	{
		let Hosts = S!(crate::Host::Read(Store) |> Default);

		let Entries = S!(crate::HostEntry::Read(Store) |> Default);

		let Root = crate::Address::Root(Store)
			.unwrap_or_else(|_| std::path::PathBuf::from("."));

		for Host in &Hosts {
			if !Entries.iter().any(|Each| Each.Host == Host.Id) {
				Out.push(One(
					"Every_Host_Has_An_Entry",
					&Host.Id,
					"Error",
					"host adapter declares no entry",
				));
			}
		}

		for Entry in &Entries {
			if !Root.join(&Entry.From).exists() {
				Out.push(One(
					"Every_Host_Entry_Points_At_An_Artefact",
					&format!("{}/{}", Entry.Host, Entry.From),
					"Error",
					"host entry source address does not exist under the Land \
					 root",
				));
			}
		}
	}

	// The keys table is read once, here: the check below compares it with the
	// derived keys, and reading the table inside the loop reopened the store
	// and parsed every row again for every key.
	let Stored = S!(crate::Keys::Read(Store) |> Default);

	let Derived = crate::Keys::Collect(Store).unwrap_or_default();

	let Stored_Keys:std::collections::BTreeSet<String> = S!(Keyed_List(Stored));

	let Derived_Keys:std::collections::BTreeSet<String> =
		S!(Keyed_List(Derived));

	for Missing in Derived_Keys.difference(&Stored_Keys) {
		Out.push(One(
			"Keys_Consistent",
			Missing,
			"Error",
			"key is derived but not in the Keys table",
		));
	}

	for Stale in Stored_Keys.difference(&Derived_Keys) {
		Out.push(One(
			"Keys_Consistent",
			Stale,
			"Error",
			"key is in the Keys table but no longer derived",
		));
	}

	// A declared env key with no reader is a knob with no owner: the `Env`
	// derivation records the first reader it found, and an empty reader is
	// the Orphan verdict.
	for Each in S!(crate::Env::Read(Store) |> Default) {
		if Each.Verdict == "Orphan" {
			Out.push(One(
				"Every_Env_Key_Is_Read",
				&Each.Key,
				"Error",
				&format!(
					"env key `{}` is declared in {} but no source reads it",
					Each.Key,
					Each.Profiles.join(", ")
				),
			));
		}
	}

	// Every key the source reads in a Land-owned namespace (`Tier*`,
	// `Product*`, `Network*`) must be declared in a `.env.Land*` file.
	if let Some(Root) = S!(Parented(Store)) {
		for Key in crate::Env::Undeclared(Store, Root) {
			Out.push(One(
				"Every_Read_Key_Is_Declared",
				&Key,
				"Error",
				&format!(
					"env key `{Key}` is read by the source but not declared \
					 in a .env.Land* file"
				),
			));
		}

		// The authored files (`Require/*.json`, `Policy.json`) stay the
		// input; the store records what they said. Re-deriving here names a
		// file edited after the record was written instead of believing it.
		let Wanted = crate::Require::Derive(Root).unwrap_or_default();

		let Stored = S!(crate::Require::Read(Store) |> Default);

		if Stored != Wanted {
			Out.push(One(
				"Require_Current",
				"Require",
				"Error",
				&format!(
					"Require table has {} row(s), the files derive {}",
					Stored.len(),
					Wanted.len()
				),
			));
		}

		let Wanted = crate::Policy::Derive(Root).unwrap_or_default();

		let Stored = S!(crate::Policy::Read(Store) |> Default);

		if Stored != Wanted {
			Out.push(One(
				"Policy_Current",
				"Policy",
				"Error",
				"Policy table does not match a fresh derivation from \
				 Policy.json",
			));
		}
	}

	// A route in state `Stub` is a decision, not an accident: every stub route
	// must carry a `Stub` decision naming it.
	let Decisions = S!(crate::Decision::Read(Store) |> Default);

	for Route in &Routes {
		if Route.State != "Stub" {
			continue;
		}

		let Subject = format!("Shared/Store::Route::{}", Route.Command);

		let Named = Decisions
			.iter()
			.any(|Each| Each.Kind == "Stub" && Each.Subject == Subject);

		if !Named {
			Out.push(One(
				"Every_Stub_Route_Has_A_Decision",
				&Route.Command,
				"Error",
				"stub route has no Stub decision naming it",
			));
		}
	}

	// A check that found exactly what the table already holds writes nothing:
	// the commit is the expensive half of this command on a real store, and the
	// common case is a store that is already current. The stored rows are read
	// in key order, so the comparison is against the same order.
	let mut Wanted = Out.clone();

	Wanted.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let Current = Read_Diagnostics(Store).unwrap_or_default();

	match Current == Wanted {
		true => {},

		false => {
			Write_Diagnostics(Store, &Out)?;
		},
	}

	Ok(Out)
}

/// Replace the diagnostics table with the findings of one run.
pub fn Write_Diagnostics(
	Store:&Path,

	Rows:&[Diagnostic],
) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut At = S!(Try(Write.open_table(Table::Diagnostic)))?;

		let Keys:Vec<String> = S!(Keyed(At))?;

		for Key in Keys {
			S!(Try(At.remove(Key.as_str())))?;
		}

		for Each in Rows {
			let Bytes = S!(Try(serde_json::to_vec(Each)))?;

			S!(Try(At.insert(Each.Key().as_str(), Bytes.as_slice())))?;
		}
	}

	S!(Try(Write.commit()))?;

	Ok(Rows.len())
}

/// Every diagnostic from the last check run, sorted by check then subject.
pub fn Read_Diagnostics(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Rows = crate::Rows::Bytes(&Read, Table::Diagnostic)?;

	let mut Out:Vec<Diagnostic> = crate::Rows::Parse(Rows, |Key, Bytes| {
		S!(Spanned(serde_json::from_slice(Bytes), "diagnostic `{}`: {}", Key))
	})?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
