//! # Store::Machine: explicit lifecycles and transitions for every artefact
//!
//! ## Contract
//!
//! - `Machine` rows MUST record one transition (`Machine, From, Event, To,
//!   Guard`); `Advance` MUST be the pure `(state, event) -> state` reducer;
//!   `States` MUST derive the state set; `Defaults` MUST be the authored table.
//! - An event with no transition from current state MUST be refused by name; a
//!   transition without a guard MUST be refused at write; a row that does not
//!   decode MUST be reported with its key.
//!
//! ## Limits
//!
//! - Missing gate/handler is an explicit state (`Open`/`Undecided`); a run
//!   advances until no transition fires.
//! - No prose lifecycle.

Family! {

	Machine,

	Schema: "Land.Knowledge.Machine/dev",

	Table: Machine,

	Title: "Machines",

	Projection: "machines",

	Field {
		Machine: String,

		From: String,

		Event: String,

		To: String,

		/// The requirement/norm/gate id that guards the transition.
		Guard: String,
	},

	Key: |Each: &Type| format!("{}:{}:{}", Each.Machine, Each.From, Each.Event),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Guard.is_empty() {
			return Err(format!(
				"transition {}:{}:{} has no guard",

				Each.Machine, Each.From, Each.Event
			));
		}

		Ok(())
	},

	Message: "every transition names its machine, from, event, to and guard",
}

/// The authored protocol machines.
fn Defaults_Decl() -> Vec<Type> {

	let Row:&[(&str, &str, &str, &str, &str)] = &[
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

		("ExtensionHost", "Absent", "Start", "Starting", "ExtensionHost"),

		("ExtensionHost", "Starting", "Activate", "Active", "ExtensionHost"),

		("ExtensionHost", "Active", "Deactivate", "Stopped", "ExtensionHost"),

		("ExtensionHost", "Active", "Crash", "Crashed", "ExtensionHost"),
	];

	Row.iter()
		.map(|(Machine, From, Event, To, Guard)| {
			Type {
				Event:Event.to_string(),

				From:From.to_string(),

				Guard:Guard.to_string(),

				Machine:Machine.to_string(),

				To:To.to_string(),
			}
		})
		.collect()
}

/// The pure reducer: the state an event leads to from `From`, or a named
/// refusal.
pub fn Advance(
	Row:&[Type],

	Machine:&str,

	From:&str,

	Event:&str,
) -> Result<String, String> {

	Row.iter()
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
pub fn States(Row:&[Type], Machine:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for Each in Row.iter().filter(|Each| Each.Machine == Machine) {
		Out.push(Each.From.clone());

		Out.push(Each.To.clone());
	}

	Out.sort();

	Out.dedup();

	Out
}
