//! # LibraryStore::Check: the compiler-like diagnostics pass
//!
//! ## Contract
//!
//! - `Check` rows `{ ID, Subject, Reads, Severity, Message }` MUST name the
//!   registered checks; `Diagnostic` rows record findings of the last `Run`.
//! - `Run::Fn(Store)` MUST evaluate the built-in checks against one snapshot
//!   and replace the diagnostics table; an empty table is a clean pass.
//! - A check without an id or subject MUST be refused at write; a stale rail,
//!   missing Cfg subscription or stale manifest MUST be named as a diagnostic.
//!
//! ## Limits
//!
//! - The store is the symbol table; checks are diagnostics, not a parser or
//!   compiler.
//! - No second diagnostic table; `Run::Fn` replaces the one table.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};
use Tabular::Table;

pub mod Run;

Family! {

	Check,

	Schema: "Land.Knowledge.Check/dev",

	Table: Check,

	Title: "Checks",

	Projection: "checks",

	Field {
		ID: String,

		Subject: String,

		Reads: Vec<String>,

		/// `Error` | `Warn`.
		Severity: String,

		Message: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Subject.is_empty() {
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
			ID:$Id.to_string(),

			Subject:$Subject.to_string(),

			Reads:S!(Texted_List($Reads)),

			Severity:String::from("Error"),

			Message:$Message.to_string(),
		} ),*]
	};
}

fn Defaults_Decl() -> Vec<Type> {
	let mut Out = Rows! {
		("Rails_Current", "Substrate/Store::Rail", &["Rail", "Capability", "Composition", "Route", "Selection"], "rails equal Rail::Reduce for the active selection"),

		("Subscription_Consistent", "Substrate/Store::Subscription", &["Subscription", "Capability", "Rail"], "every compiled capability has a rail and a Cfg subscription"),

		("Manifest_Consistent", "Substrate/Store::Manifest", &["Manifest", "Rail", "Capability", "Route", "Composition"], "manifest equals Derive_From_Rails for the active composition"),

		("Key_Consistent", "Substrate/Store::Key", &["Key", "Capability", "Composition", "Route", "Reducer", "Feature", "Check", "Requirement", "Subscription"], "the Key table equals Key::Collect (no missing or stale key)"),

		("Check_Consistent", "Substrate/Store::Check", &["Check"], "the Check table equals Check::Defaults() ids"),

		("Reducer_Consistent", "Substrate/Store::Reducer", &["Reducer"], "the Reducer table equals Reducer::Defaults() ids"),

		("Schema_Migration_Safe", "Substrate/Store::Migration", &["Metadata"], "every stored projection schema equals the family's current schema (a breaking change needs a migration)"),

		("Reducer_Acyclic", "Substrate/Store::Reducer", &["Reducer"], "the reducer graph has no cycle (Reads/Writes over the Reducer table)"),

		("Every_Connection_Names_A_Reducer", "Substrate/Store::Connection", &["Connection", "Reducer"], "every connection names a source and a target reducer that exists"),

		("Connection_Acyclic", "Substrate/Store::Connection", &["Connection"], "the connection graph has no cycle"),

		("Every_Reducer_Has_A_Dispatcher", "Substrate/Store::Reducer", &["Reducer"], "every Store-owned reducer declared in the Reducer table has a dispatcher in Reducer::Run"),

		("Every_Reducer_Is_Isolated", "Substrate/Store::Reducer", &["Reducer"], "the reducer dispatch body touches the store only: no fs, net or process calls"),

		("Every_View_Reads_A_Family", "Substrate/Store::View", &["View"], "every view reads only tables that families own"),

		("Every_Projection_Matches_A_View", "Substrate/Store::View", &["View", "Family"], "every `Store/<Title>` view names a projected family and outputs `<Title>.md`"),

		("Requirement_Consistent", "Substrate/Store::Requirement", &["Requirement"], "every requirement has element/id/subject/predicate/gate/status and a valid status (Declared, Satisfied, Open, Refused, Waived)"),

		("Projection_Tables", "Substrate/Store::Model", &["Model"], "every generated Model table is well formed: each row has the same unescaped pipe count as its header"),

		("Every_Exit_Is_Modelled", "Substrate/Store::Terminal", &["Terminal"], "every exit-shaped call site in Mountain, Cocoon and SideCar resolves to a Terminal row at path:line"),

		("Machine_Terminal_States", "Substrate/Store::Machine", &["Machine"], "every machine has an initial state and at least one terminal state (a state with no outgoing transition)"),

		("Every_StateFamily_Has_A_Machine", "Substrate/Store::StateFamily", &["StateFamily", "Machine"], "every StateFamily derived from a machine names a machine that has transitions"),

		("Every_Landed_Edit_Is_A_Row", "Substrate/Store::Change", &["Change"], "every change row names a path, a 64-hex after digest and a date"),

		("Every_Boundary_Names_A_Service", "Substrate/Store::Boundary", &["Boundary", "Service"], "every boundary names a service that exists in the Service table"),

		("Every_Event_Names_A_StateFamily", "Substrate/Store::Event", &["Event"], "every event names a service and a module and is an onDid*/onWill* member"),

		("Every_Schema_Has_A_Major", "Substrate/Store::Family", &["Family"], "every family schema id names a major suffix"),

		("Projection_Honours_Selection", "Substrate/Store::Projector", &["Receipt"], "every projection receipt id names the first 12 of its 64-hex output digest"),

		("Every_State_Enum_Is_Modelled", "Substrate/Store::StateFamily", &["StateFamily"], "every const enum matching the state suffixes in the pinned source resolves to a StateFamily row at module:line"),

		("Every_State_Event_Is_Modelled", "Substrate/Store::Event", &["Event"], "every Event row matches an onDid* member at its module and line in the pinned source"),

		("Every_Extension_Point_Is_Modelled", "Substrate/Store::ExtensionPoint", &["ExtensionPoint"], "every extensionPoint declaration in the pinned source resolves to an ExtensionPoint row at module:line"),

		("Every_Keybinding_Is_Modelled", "Substrate/Store::Keybinding", &["Keybinding"], "every Keybinding row names a module in the pinned source and a line within it"),

		("Every_Menu_Is_Modelled", "Substrate/Store::Menu", &["Menu"], "every Menu row names a module in the pinned source and a line within it"),

		("Every_Document_Event_Is_Modelled", "Substrate/Store::Event", &["Event", "State", "Delta"], "every event the Document state derivation listens to (textfiles.ts, textModel.ts) is an Event row"),


		("Every_Element_Publishes_And_Polls", "Substrate/Store::Poll", &["Poll", "Claim"], "every claim an Element holds has its needs satisfied in the store"),

		("Element_Changes_Projection_Current", "Substrate/Store::Projector", &["Change", "Model"], "every Element with a Model directory has a Model/Changes.md headed for that Element"),

		("Every_Round_Names_Input_And_State", "Substrate/Store::Round", &["Round"], "every round names its input digest and state hash"),

		("Every_Family_Has_A_Reference", "Substrate/Store::Reference", &["Reference"], "every family names a reference model or an explicit none with a reason"),

		("Every_Family_Is_Converted", "Substrate/Store::Family", &["Family"], "no Store family module hand-rolls Write/Read outside Family!"),

		("Every_Family_Has_A_Digest", "Substrate/Store::Family", &["Family"], "every non-empty family records Metadata/<Family>/digest equal to its table digest"),

		("Every_Derived_Key_Has_An_Evaluator", "Substrate/Store::Derived", &["Family"], "every derived key family has an evaluator in Derived::Eval"),

		("Every_Family_Has_A_Consistent_Check", "Substrate/Store::Family", &["Family", "Check"], "every declared family has a derived consistent check in the Check table"),

		("Every_Check_Has_An_Evaluator", "Substrate/Store::Check", &["Check"], "every declared check id has an evaluator in Check::Run"),

		("Every_Evaluator_Is_A_Check", "Substrate/Store::Check", &["Check"], "every evaluator in Check::Run belongs to a declared check id"),

		("Every_Env_Key_Is_Read", "Substrate/Store::Env", &["Env"], "every env key declared in a .env.Land* file has a reader in the source"),

		("Every_Read_Key_Is_Declared", "Substrate/Store::Env", &["Env"], "every Land env key read by the source is declared in a .env.Land* file"),

		("Require_Current", "Substrate/Store::Require", &["Require"], "the Require table equals a fresh derivation from Require/*.json"),

		("Every_Stub_Route_Has_A_Decision", "Substrate/Store::Route", &["Route", "Decision"], "every route in state Stub has a Decision row of kind Stub naming it"),

		("Boundary_Matches_Derive", "Substrate/Store::Boundary", &["Boundary", "Service", "Channel", "Proxy", "Schema"], "the Boundary table equals Boundary::Derive from the service, channel, proxy and schema tables"),

		("Candidate_Admitted_Has_Digests", "Substrate/Store::Candidate", &["Candidate"], "every admitted candidate names its tool, input digest and output digest"),

		("Corpus_Redacted", "Substrate/Store::Turn", &["Turn"], "no recorded turn carries a personal path (/Users/, /home/, \\Users\\) in its args or output"),

		("Every_Port_Has_A_Lifecycle", "Substrate/Store::Port", &["Port", "Machine"], "every port names a machine whose transitions use only the port's hooks"),

		("Every_Export_Hook_Has_A_Handler", "Substrate/Store::Procedure", &["Port", "Step"], "every non-retire hook of Procedure/Export has a handler in Procedure::Export_Handlers"),

		("Every_Infer_Hook_Has_A_Handler", "Substrate/Store::Procedure", &["Port", "Step"], "every non-retire hook of Procedure/Infer has a handler in Procedure::Infer_Handlers"),

		("Every_Substitute_Hook_Has_A_Handler", "Substrate/Store::Procedure", &["Port", "Step"], "every non-retire hook of Procedure/Substitute has a handler in Procedure::Substitute_Handlers"),

		("Every_Settled_Step_Has_A_Receipt", "Substrate/Store::Procedure", &["Step", "Receipt"], "a fully settled procedure plan has a receipt whose output is its plan digest and rule its procedure"),

		("Every_Host_Has_An_Entry", "Substrate/Store::Host", &["Host", "Host_Entry"], "every host adapter declares at least one entry"),

		("Every_Consumer_Names_A_Service", "Substrate/Store::Consumer", &["Consumer", "Service"], "every consumer row names a service row key that exists"),

		("Every_Consumer_Names_A_Context", "Substrate/Store::Consumer", &["Consumer"], "every consumer row names a known context"),

		("Service_Dependents_Match_Consumers", "Substrate/Store::Consumer", &["Service", "Consumer"], "each service's Dependents count equals its Consumer rows"),

		("Every_Host_Entry_Points_At_An_Artefact", "Substrate/Store::Host_Entry", &["Host_Entry"], "every host entry's source address exists under the Land root"),

		("Every_Tool_Names_Tables", "Substrate/Store::Tool", &["Tool"], "every tool reads and writes only known tables or families"),

		("Turn_Chain_Consistent", "Substrate/Store::Turn", &["Turn"], "each session's Model turns form a contiguous sequence from 1 with recorded input and output digests"),

		("Mining_Replay", "Substrate/Store::Turn", &["Turn", "Candidate"], "every mine turn's written candidates exist in the Candidate table"),

		("Every_Motif_Is_Claimed_Or_Decided", "Substrate/Store::Mined", &["Mined", "Decision"], "every mined motif is claimed or has an Ignore decision: no silent unclaimed motif"),

		("Every_Export_Has_A_Dialect", "Substrate/Store::Export", &["Export", "Dialect"], "every export names a dialect row and an operation that dialect declares"),
	};

	for Each in Derive() {
		if Out.iter().any(|One| One.ID == Each.ID) {
			continue;
		}

		Out.push(Each);
	}

	Out
}

/// Checks derived from the family declarations: one `<Family>_Consistent` row
/// per `Family!` declaration, so a family cannot be added without its check.
pub fn Derive() -> Vec<Type> {
	crate::Family::All()
		.into_iter()
		.map(|Each| {
			Type {
				ID:Each.Check.to_string(),

				Message:Each.Message.to_string(),

				Reads:Each.Reads.iter().map(|One| One.to_string()).collect(),

				Severity:String::from("Error"),

				Subject:Each.Subject.to_string(),
			}
		})
		.collect()
}

/// The check ids `Check::Run` has an evaluator for. Family-derived checks are
/// evaluated by the generic family loop and need no entry here.
pub fn Evaluators() -> Vec<String> {
	// Derived from the source, not a second hand-kept list: a declared check id
	// has an evaluator when its literal appears more than once across
	// `Check.rs` and the `Check::Run` leaves - the declaration row and the
	// evaluator that pushes its diagnostic.
	let Source:&str = crate::Check::Run::Sources;

	Defaults()
		.into_iter()
		.map(|Each| Each.ID)
		.filter(|ID| Source.matches(&format!("\"{ID}\"")).count() >= 2)
		.collect()
}

fn One(Check:&str, Subject:&str, Severity:&str, Message:&str) -> Diagnostic {
	Diagnostic {
		Check:Check.to_string(),

		Digest:Operational::Seal::Digest(&[Check, Subject, Severity, Message]),

		Message:Message.to_string(),

		Severity:Severity.to_string(),

		Subject:Subject.to_string(),
	}
}

/// Replace the diagnostics table with the findings of one run.
pub fn Write_Diagnostics(
	Store:&Path,

	Rows:&[Diagnostic],
) -> Result<usize, String> {
	// Encode before the transaction opens, then write through
	// `Family::Txn_Write`: `Check::Run` is a reducer arm of `Cascade::Run`, so
	// this runs inside the cascade's transaction and must reuse the held handle
	// instead of opening a second `Database` on the same file in the same
	// process.
	let Encoded:Vec<(String, Vec<u8>)> = Rows
		.iter()
		.map(|Each| {
			let Bytes = S!(Try(serde_json::to_vec(Each)))?;

			Ok((Each.Key(), Bytes))
		})
		.collect::<Result<Vec<_>, String>>()?;

	crate::Family::Txn_Write(Store, |Write| {
		let mut At = S!(Try(Write.open_table(Table::Diagnostic)))?;

		let Keys:Vec<String> = S!(Keyed(At))?;

		for Key in Keys {
			S!(Try(At.remove(Key.as_str())))?;
		}

		for (Key, Bytes) in &Encoded {
			S!(Try(At.insert(Key.as_str(), Bytes.as_slice())))?;
		}

		Ok(Encoded.len())
	})
}

/// Every diagnostic from the last check run, sorted by check then subject.
pub fn Read_Diagnostics(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Rows = Tabular::Row::Bytes(&Read, Table::Diagnostic)?;

	let mut Out:Vec<Diagnostic> = Tabular::Row::Parse(Rows, |Key, Bytes| {
		S!(Spanned(serde_json::from_slice(Bytes), "diagnostic `{}`: {}", Key))
	})?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
