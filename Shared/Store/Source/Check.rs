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
use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Check/dev";

/// One registered check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Subject:String,

	pub Reads:Vec<String>,

	/// `Error` | `Warn`.
	pub Severity:String,

	pub Message:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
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

			Reads:$Reads.iter().map(|Each| Each.to_string()).collect(),

			Severity:String::from("Error"),

			Message:$Message.to_string(),
		} ),*]
	};
}

pub fn Defaults() -> Vec<Type> {
	let mut Out = Rows! {
		("Rails_Current", "Shared/Store::Rail", &["Rail", "Capability", "Composition", "Route", "Selection"], "rails equal Rail::Reduce for the active selection"),

		("Subscription_Consistent", "Shared/Store::Subscription", &["Subscription", "Capability", "Rail"], "every compiled capability has a rail and a Cfg subscription"),

		("Manifest_Consistent", "Shared/Store::Manifest", &["Manifest", "Rail", "Capability", "Route", "Composition"], "manifest equals Derive_From_Rails for the active composition"),

		("Keys_Consistent", "Shared/Store::Keys", &["Keys", "Capability", "Composition", "Route", "Reducer", "Feature", "Check", "Requirement", "Subscription"], "the Keys table equals Keys::Collect (no missing or stale key)"),

		("Feature_Consistent", "Shared/Store::Feature", &["Feature", "Capability", "Reducer", "Rail", "Check"], "every feature names an existing capability, reducer, check and rail"),

		("Need_Consistent", "Shared/Store::Need", &["Need", "Keys"], "every Need names a tool, a Use door, a reason and a gate, and has a Need key"),

		("Check_Consistent", "Shared/Store::Check", &["Check"], "the Check table equals Check::Defaults() ids"),

		("Reducer_Consistent", "Shared/Store::Reducer", &["Reducer"], "the Reducer table equals Reducer::Defaults() ids"),

		("Route_Consistent", "Shared/Store::Route", &["Route", "Capability"], "every route names a handler and owner, and an existing capability when set"),

		("Requirement_Consistent", "Shared/Store::Requirement", &["Requirement"], "every requirement has element/id/subject/predicate/gate/status and a valid status (Declared, Satisfied, Open, Refused, Waived)"),

		("Capability_Consistent", "Shared/Store::Capability", &["Capability"], "every capability has an id and provider; a compiled capability has a feature name and tokens"),

		("Composition_Consistent", "Shared/Store::Composition", &["Composition", "Capability"], "every composition has an id and capabilities, and names existing capabilities"),

		("Projection_Tables", "Shared/Store::Model", &["Model"], "every generated Model table is well formed: each row has the same unescaped pipe count as its header"),

		("Terminal_Consistent", "Shared/Store::Terminal", &["Terminal"], "every terminal has an id, owner, kind, trigger, code, gate and non-empty cleanup steps"),

		("Every_Exit_Is_Modelled", "Shared/Store::Terminal", &["Terminal"], "every exit-shaped call site in Mountain, Cocoon and SideCar resolves to a Terminal row at path:line"),

		("Machine_Terminal_States", "Shared/Store::Machine", &["Machine"], "every machine has an initial state and at least one terminal state (a state with no outgoing transition)"),

		("Every_Family_Has_A_Consistent_Check", "Shared/Store::Family", &["Family", "Check"], "every declared family has a derived consistent check in the Check table"),

		("Every_Check_Has_An_Evaluator", "Shared/Store::Check", &["Check"], "every declared check id has an evaluator in Check::Run"),
	};

	Out.extend(Derive());

	Out
}

/// Checks derived from the family declarations: one `<Family>_Consistent` row
/// per `Family!` declaration, so a family cannot be added without its check.
pub fn Derive() -> Vec<Type> {
	crate::Family::All()
		.into_iter()
		.map(|Each| Type {
			Id:Each.Check.to_string(),

			Subject:Each.Subject.to_string(),

			Reads:Each.Reads.iter().map(|One| One.to_string()).collect(),

			Severity:String::from("Error"),

			Message:Each.Message.to_string(),
		})
		.collect()
}

/// The check ids `Check::Run` has an evaluator for. Family-derived checks are
/// evaluated by the generic family loop and need no entry here.
pub fn Evaluators() -> &'static [&'static str] {
	&[
		"Rails_Current",
		"Subscription_Consistent",
		"Manifest_Consistent",
		"Keys_Consistent",
		"Feature_Consistent",
		"Need_Consistent",
		"Check_Consistent",
		"Reducer_Consistent",
		"Route_Consistent",
		"Requirement_Consistent",
		"Capability_Consistent",
		"Composition_Consistent",
		"Projection_Tables",
		"Terminal_Consistent",
		"Every_Exit_Is_Modelled",
		"Machine_Terminal_States",
		"Every_Family_Has_A_Consistent_Check",
		"Every_Check_Has_An_Evaluator",
	]
}

fn One(Check:&str, Subject:&str, Severity:&str, Message:&str) -> Diagnostic {
	Diagnostic {
		Check:Check.to_string(),

		Subject:Subject.to_string(),

		Severity:Severity.to_string(),

		Message:Message.to_string(),

		Digest:crate::Model::Digest_Of(&format!(
			"{Check}|{Subject}|{Severity}|{Message}"
		)),
	}
}

/// Evaluate the built-in checks against the store and replace the diagnostics
/// table.
pub fn Run(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let Capabilities = crate::Capability::Read(Store)?;

	let Compositions = crate::Composition::Read(Store)?;

	let Routes = crate::Route::Read(Store)?;

	let Selection = crate::Selection::Active(Store)?;

	let Rails = crate::Rail::Read(Store).unwrap_or_default();

	let Subscriptions = crate::Subscription::Read(Store).unwrap_or_default();

	let Manifests = crate::Manifest::Read(Store).unwrap_or_default();

	// The checks below ask about rows by id, and each of those questions was a
	// pass over the whole table - so a check over n features and m rails cost
	// n times m. The rows are indexed once, here, and every question after this
	// is one lookup in a B+-tree.
	let Rails_By_Id:BBTreeMap<&str, &crate::Rail::Type> =
		Rails.iter().map(|Each| (Each.Id.as_str(), Each)).collect();

	let Capabilities_By_Id:BBTreeMap<&str, &crate::Capability::Type> =
		Capabilities.iter().map(|Each| (Each.Id.as_str(), Each)).collect();

	let Compositions_By_Id:BBTreeMap<&str, &crate::Composition::Type> =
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

	match crate::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Selection.Composition,
		&Rails,
	) {
		Ok((Expected, _)) => {
			for Each in &Expected {
				match Rails_By_Id.get(Each.Id.as_str()) {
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

		if !Rails_By_Id.contains_key(Rail.as_str()) {
			Out.push(One(
				"Subscription_Consistent",
				&Rail,
				"Error",
				"rail is absent",
			));
		}

		let Flag = format!("land_cap_{}", Capability.Feature);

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
		Compositions_By_Id.get(Selection.Composition.as_str())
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

	let Features = crate::Feature::Read(Store).unwrap_or_default();

	let Checks = Read(Store).unwrap_or_default();

	let Reducers = crate::Reducer::Read(Store).unwrap_or_default();

	let Schema = crate::Schema::Read(Store).unwrap_or_default();

	// The same indexing for the tables the feature checks ask about.
	let Schema_By_Id:BBTreeMap<&str, ()> =
		Schema.iter().map(|Each| (Each.Id.as_str(), ())).collect();

	let Reducers_By_Id:BBTreeMap<&str, ()> =
		Reducers.iter().map(|Each| (Each.Id.as_str(), ())).collect();

	let Checks_By_Id:BBTreeMap<&str, ()> =
		Checks.iter().map(|Each| (Each.Id.as_str(), ())).collect();

	for Feature in &Features {
		if !Feature.Type.is_empty()
			&& !Schema_By_Id.contains_key(Feature.Type.as_str())
		{
			Out.push(One(
				"Feature_Consistent",
				&Feature.Id,
				"Error",
				"feature type is not in Schema",
			));
		}

		if !Capabilities_By_Id.contains_key(Feature.Capability.as_str()) {
			Out.push(One(
				"Feature_Consistent",
				&Feature.Id,
				"Error",
				"capability is absent",
			));
		}

		if !Reducers_By_Id.contains_key(Feature.Reducer.as_str()) {
			Out.push(One(
				"Feature_Consistent",
				&Feature.Id,
				"Error",
				"reducer is absent",
			));
		}

		for Rail in &Feature.Rails {
			if !Rails_By_Id.contains_key(Rail.as_str()) {
				Out.push(One(
					"Feature_Consistent",
					Rail,
					"Error",
					"feature rail is absent",
				));
			}
		}

		for Check in &Feature.Checks {
			if !Checks_By_Id.contains_key(Check.as_str()) {
				Out.push(One(
					"Feature_Consistent",
					Check,
					"Error",
					"feature check is absent",
				));
			}
		}
	}

	for Requirement in crate::Requirement::Read(Store).unwrap_or_default() {
		let Fields = [
			&Requirement.Element,
			&Requirement.Id,
			&Requirement.Subject,
			&Requirement.Predicate,
			&Requirement.Gate,
			&Requirement.Status,
		];

		if Fields.iter().any(|Each| Each.is_empty()) {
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

	for Capability in &Capabilities {
		if Capability.Id.is_empty() || Capability.Provided_By.is_empty() {
			Out.push(One(
				"Capability_Consistent",
				&Capability.Id,
				"Error",
				"capability is missing its id or provider",
			));
		}

		if Capability.Compiled
			&& (Capability.Feature.is_empty() || Capability.Tokens.is_empty())
		{
			Out.push(One(
				"Capability_Consistent",
				&Capability.Id,
				"Error",
				"compiled capability needs a feature name and tokens",
			));
		}
	}

	for Composition in &Compositions {
		if Composition.Id.is_empty() || Composition.Capabilities.is_empty() {
			Out.push(One(
				"Composition_Consistent",
				&Composition.Id,
				"Error",
				"composition is missing its id or capabilities",
			));
		}

		for Named in &Composition.Capabilities {
			if !Capabilities_By_Id.contains_key(Named.as_str()) {
				Out.push(One(
					"Composition_Consistent",
					&Composition.Id,
					"Error",
					&format!(
						"composition names capability `{Named}` that does not \
						 exist"
					),
				));
			}
		}
	}

	if let Some(Root) = Store.parent().and_then(|Each| Each.parent()) {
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

		for File in Files {
			let Ok(Text) = std::fs::read_to_string(&File) else {
				continue;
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
						Out.push(One(
							"Projection_Tables",
							&format!(
								"{}:{}",
								File.strip_prefix(Root)
									.unwrap_or(&File)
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
		}
	}

	let Terminals = crate::Terminal::Read(Store).unwrap_or_default();

	for Terminal in &Terminals {
		let Fields = [
			&Terminal.Id,
			&Terminal.Owner,
			&Terminal.Kind,
			&Terminal.Trigger,
			&Terminal.Code,
			&Terminal.Gate,
		];

		if Fields.iter().any(|Each| Each.is_empty())
			|| Terminal.Cleanup.iter().any(|Each| Each.is_empty())
		{
			Out.push(One(
				"Terminal_Consistent",
				&Terminal.Id,
				"Error",
				"terminal is missing a field or has an empty cleanup step",
			));
		}
	}

	if let Some(Root) = Store.parent().and_then(|Each| Each.parent()) {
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
			"Element/Mountain/Source",
			"Element/SideCar/Source",
			"Element/Cocoon/Source",
		] {
			let mut Files = Vec::new();

			Walk(&Root.join(Element), &mut Files);

			for File in Files {
				let Ok(Text) = std::fs::read_to_string(&File) else {
					continue;
				};

				let Relative = File
					.strip_prefix(Root)
					.unwrap_or(&File)
					.display()
					.to_string();

				if Relative.ends_with("Binary/Shutdown/Exit.rs") {
					continue;
				}

				for (Index, Line) in Text.lines().enumerate() {
					if Line.trim_start().starts_with("//") {
						continue;
					}

					if Patterns.iter().any(|Each| Line.contains(Each)) {
						let At = format!("{}:{}", Relative, Index + 1);

						if !Terminals.iter().any(|Each| Each.Trigger == At) {
							Out.push(One(
								"Every_Exit_Is_Modelled",
								&At,
								"Error",
								"exit boundary is not modelled: add a \
								 Terminal row with this trigger",
							));
						}
					}
				}
			}
		}
	}

	let Machines = crate::Machine::Read(Store).unwrap_or_default();

	let mut Families:std::collections::BTreeMap<
		String,
		Vec<&crate::Machine::Type>,
	> = std::collections::BTreeMap::new();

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

	let Stored_Checks:std::collections::BTreeSet<String> = Read(Store)
		.unwrap_or_default()
		.into_iter()
		.map(|Each| Each.Id)
		.collect();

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
			crate::Family::All()
				.into_iter()
				.map(|Each| Each.Check.to_string()),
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

	for Route in crate::Route::Read(Store).unwrap_or_default() {
		if Route.Handler.is_empty() || Route.Owner.is_empty() {
			Out.push(One(
				"Route_Consistent",
				&Route.Command,
				"Error",
				"route is missing its handler or owner",
			));
		}

		if !Route.Capability.is_empty()
			&& !Capabilities.iter().any(|Each| Each.Id == Route.Capability)
		{
			Out.push(One(
				"Route_Consistent",
				&Route.Command,
				"Error",
				"route names a capability that does not exist",
			));
		}
	}

	// The keys table is read once, here: the loop below asks whether each need
	// has a key, and reading the table inside it reopened the store and parsed
	// every row again for every need.
	let Stored = crate::Keys::Read(Store).unwrap_or_default();

	let Keyed:std::collections::BTreeSet<String> =
		Stored.iter().map(|Each| Each.Key()).collect();

	for Need in crate::Need::Read(Store).unwrap_or_default() {
		if Need.Use.is_empty() || Need.Reason.is_empty() || Need.Gate.is_empty()
		{
			Out.push(One(
				"Need_Consistent",
				&Need.Tool,
				"Error",
				"Need is missing its Use door, reason or gate",
			));
		}

		let Key = format!("Need/{}", Need.Tool);

		if !Keyed.contains(&Key) {
			Out.push(One(
				"Need_Consistent",
				&Need.Tool,
				"Error",
				"Need has no key in the Keys table",
			));
		}
	}

	let Derived = crate::Keys::Collect(Store).unwrap_or_default();

	let Stored_Keys:std::collections::BTreeSet<String> =
		Stored.iter().map(|Each| Each.Key()).collect();

	let Derived_Keys:std::collections::BTreeSet<String> =
		Derived.iter().map(|Each| Each.Key()).collect();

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

/// Replace the check table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At =
			Write.open_table(Table::Check).map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Rows {
			if Each.Id.is_empty() || Each.Subject.is_empty() {
				return Err(String::from("a check needs an id and a subject"));
			}

			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every check the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let Rows = crate::Rows::Bytes(&Read, Table::Check)?;

	let mut Out:Vec<Type> = crate::Rows::Parse(Rows, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("check `{}`: {Problem}", Key))
	})?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Replace the diagnostics table with the findings of one run.
pub fn Write_Diagnostics(
	Store:&Path,

	Rows:&[Diagnostic],
) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Diagnostic)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Rows {
			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every diagnostic from the last check run, sorted by check then subject.
pub fn Read_Diagnostics(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let Rows = crate::Rows::Bytes(&Read, Table::Diagnostic)?;

	let mut Out:Vec<Diagnostic> = crate::Rows::Parse(Rows, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("diagnostic `{}`: {Problem}", Key))
	})?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
