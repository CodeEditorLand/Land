//! # Store::Machine: explicit lifecycles and transitions for every artefact
//!
//! ## What this is
//!
//! The `Machine` table: one row per transition - `Machine, From, Event, To,
//! Guard`. `Advance` is the pure reducer `(state, event) -> state`, refusing an
//! event that has no transition for that state; `States` derives the state set
//! from the transitions; `Defaults` is the authored table for the protocol's
//! machines (Requirement, Hole, Boundary, Route, Fact, Norm, Round).
//!
//! ## Why it exists
//!
//! Every step of the protocol was prose or a convention. As records, a missing
//! gate or handler is an explicit state (Open/Undecided), a transition without
//! a guard is refused, and a run is the driver advancing machines until no
//! transition fires.
//!
//! ## What it refuses
//!
//! - An event with no transition from the current state: refused by name.
//! - A transition without a guard: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Machine/dev";

/// One transition of one machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Machine:String,

	pub From:String,

	pub Event:String,

	pub To:String,

	/// The requirement/norm/gate id that guards the transition.
	pub Guard:String,
}

impl Type {
	/// The store key: one transition per machine, state and event.
	pub fn Key(&self) -> String {
		format!("{}:{}:{}", self.Machine, self.From, self.Event)
	}
}

/// The authored protocol machines.
pub fn Defaults() -> Vec<Type> {
	let Rows:&[(&str, &str, &str, &str, &str)] = &[
		("Requirement", "Open", "Gate", "Satisfied", "Model::Gate"),
		("Requirement", "Open", "Fail", "Violated", "Gate"),
		("Requirement", "Satisfied", "Drift", "Open", "Model::Gate"),
		("Requirement", "Open", "Waive", "Waived", "Decision"),
		("Requirement", "Violated", "Fix", "Open", "Change"),
		("Hole", "Open", "Fill", "Filled", "Substitution"),
		("Hole", "Open", "Stub", "Stub", "Decision"),
		("Hole", "Open", "Refuse", "Refused", "Decision"),
		("Hole", "Stub", "Fill", "Filled", "Substitution"),
		("Boundary", "Discovered", "Contract", "Contracted", "Schema"),
		("Boundary", "Contracted", "Bridge", "Bridged", "Impl"),
		("Boundary", "Bridged", "Verify", "Substituted", "Differential"),
		("Boundary", "Substituted", "Retire", "Retired", "Prune"),
		("Route", "Undecided", "Decide", "Routed", "Decision"),
		("Route", "Undecided", "Delegate", "Delegated", "Decision"),
		("Route", "Undecided", "Refuse", "Refused", "Decision"),
		("Route", "Routed", "Verify", "Verified", "Gate"),
		("Fact", "Registered", "Derive", "Derived", "Collector"),
		("Fact", "Derived", "Project", "Projected", "Projection"),
		("Fact", "Projected", "Require", "Required", "Model::Check"),
		("Fact", "Required", "Gate", "Gated", "Gate"),
		("Fact", "Gated", "Receipt", "Receipted", "Receipt"),
		("Fact", "Receipted", "Land", "Landed", "Change"),
		("Norm", "Authored", "Instantiate", "Instantiated", "Subjects"),
		("Norm", "Instantiated", "Enforce", "Enforced", "Gate"),
		("Norm", "Enforced", "Gate", "Satisfied", "Gate"),
		("Norm", "Enforced", "Fail", "Open", "Gate"),
		("Round", "Idle", "Derive", "Deriving", "Clock"),
		("Round", "Deriving", "Project", "Projecting", "Model"),
		("Round", "Projecting", "Require", "Requiring", "Requirement"),
		("Round", "Requiring", "Gate", "Gating", "Gate"),
		("Round", "Gating", "Receipt", "Receipting", "Receipt"),
		("Round", "Receipting", "Land", "Landing", "Change"),
		("Round", "Landing", "Settle", "Converged", "Round"),
		("Document", "Opened", "Open", "Clean", "File"),
		("Document", "Clean", "Edit", "Dirty", "Change"),
		("Document", "Dirty", "Edit", "Dirty", "Change"),
		("Document", "Dirty", "Save", "Clean", "Storage"),
		("Document", "Clean", "Close", "Closed", "Window"),
		("Document", "Dirty", "Close", "Closed", "Decision"),
		("Document", "Dirty", "SaveError", "Dirty", "Storage"),
		("Document", "Dirty", "Revert", "Clean", "Storage"),
		("Lifecycle", "Starting", "Ready", "Ready", "Window"),
		("Lifecycle", "Ready", "Restore", "Restored", "Workspace"),
		("Lifecycle", "Restored", "Eventually", "Eventually", "Window"),
		("Lifecycle", "Eventually", "Shutdown", "ShuttingDown", "Decision"),
		("Lifecycle", "ShuttingDown", "Veto", "Eventually", "Decision"),
		("Lifecycle", "ShuttingDown", "Shutdown", "Shutdown", "ExitBoundary"),
		("Lifecycle", "Shutdown", "Reload", "Starting", "StartupKind"),
		("Workspace", "Absent", "Open", "Open", "Workspace"),
		("Workspace", "Open", "ChangeFolders", "Changed", "Workspace"),
		("Workspace", "Changed", "ChangeFolders", "Changed", "Workspace"),
		("Workspace", "Open", "Close", "Closed", "Window"),
		("Workspace", "Changed", "Close", "Closed", "Window"),
		("Window", "Absent", "Create", "Visible", "Window"),
		("Window", "Visible", "Resize", "Visible", "Window"),
		("Window", "Visible", "Focus", "Visible", "Window"),
		("Window", "Visible", "Blur", "Visible", "Window"),
		("Window", "Visible", "Close", "Closed", "Window"),
		("Configuration", "Default", "Load", "Loaded", "Storage"),
		("Configuration", "Loaded", "Update", "Updated", "Storage"),
		("Configuration", "Updated", "Update", "Updated", "Storage"),
		("Configuration", "Updated", "Apply", "Applied", "Window"),
		("Storage", "Empty", "Load", "Loaded", "Storage"),
		("Storage", "Loaded", "Write", "Written", "Storage"),
		("Storage", "Written", "Write", "Written", "Storage"),
		("Storage", "Written", "Flush", "Flushed", "Storage"),
		("ExtensionHost", "Absent", "Start", "Starting", "Cocoon"),
		("ExtensionHost", "Starting", "Activate", "Active", "Cocoon"),
		("ExtensionHost", "Active", "Deactivate", "Stopped", "Cocoon"),
		("ExtensionHost", "Active", "Crash", "Crashed", "Cocoon"),
];

	Rows.iter()
		.map(|(Machine, From, Event, To, Guard)| {
			Type {
				Machine:Machine.to_string(),

				From:From.to_string(),

				Event:Event.to_string(),

				To:To.to_string(),

				Guard:Guard.to_string(),
			}
		})
		.collect()
}

/// The pure reducer: the state an event leads to from `From`, or a named
/// refusal.
pub fn Advance(
	Rows:&[Type],

	Machine:&str,

	From:&str,

	Event:&str,
) -> Result<String, String> {
	Rows.iter()
		.find(|Each| {
			Each.Machine == Machine && Each.From == From && Each.Event == Event
		})
		.map(|Each| Each.To.clone())
		.ok_or_else(|| {
			format!(
				"machine `{Machine}` has no transition `{Event}` from `{From}`"
			)
		})
}

/// The states a machine can be in (every `From` and `To`), sorted.
pub fn States(Rows:&[Type], Machine:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Each in Rows.iter().filter(|Each| Each.Machine == Machine) {
		Out.push(Each.From.clone());

		Out.push(Each.To.clone());
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Replace the machine table with the rows (defaults or authored).
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Machine)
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
			if Each.Guard.is_empty() {
				return Err(format!(
					"machine `{}` transition `{}` from `{}` has no guard",
					Each.Machine, Each.Event, Each.From
				));
			}

			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}

		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For("machines").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every transition the store holds, sorted by machine, state and event.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Machine) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("machine `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
