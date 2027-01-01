//! # LibraryStore::Lifecycle::Machine: explicit lifecycles and transitions for every artefact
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
//! - Schema index: declares the children `Advance` and `States`; callers name
//!   the leaves `Machine::Advance::Fn` and `Machine::States::Fn`.

#[path = "Machine/Advance.rs"]
pub mod Advance;

#[path = "Machine/States.rs"]
pub mod States;

Family! {

	Machine,

	Schema: "Land.Knowledge.Machine/dev",

	Table: Tabular::Storage::Table::Structure::Flow::Machine::Const,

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

	{
		let Eliminated:&[(&str, &str, &str, &str, &str)] = &[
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

			(
				"Lifecycle",

				"ShuttingDown",

				"Shutdown",

				"Shutdown",

				"ExitBoundary",
			),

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

			(
				"ExtensionHost",

				"Starting",

				"Activate",

				"Active",

				"ExtensionHost",
			),

			(
				"ExtensionHost",

				"Active",

				"Deactivate",

				"Stopped",

				"ExtensionHost",
			),

			("ExtensionHost", "Active", "Crash", "Crashed", "ExtensionHost"),

			(
				"Generation",

				"Discovered",

				"Plan",

				"Planned",

				"Model::Generation",
			),

			("Generation", "Planned", "Model", "Derived", "Input"),

			("Generation", "Derived", "Render", "Rendered", "Renderer"),

			("Generation", "Rendered", "Validate", "Validated", "Check"),

			("Generation", "Validated", "Compare", "Compared", "Diff"),

			("Generation", "Compared", "Write", "Written", "Effect"),

			("Generation", "Compared", "Skip", "Unchanged", "Diff"),

			("Generation", "Written", "Verify", "Verified", "Check"),

			("Generation", "Unchanged", "Verify", "Verified", "Check"),

			("Generation", "Discovered", "Fail", "Failed", "Error"),

			("Generation", "Planned", "Fail", "Failed", "Error"),

			("Generation", "Derived", "Fail", "Failed", "Error"),

			("Generation", "Rendered", "Fail", "Failed", "Error"),

			("Generation", "Validated", "Fail", "Failed", "Error"),

			("Generation", "Compared", "Fail", "Failed", "Error"),
		];

		Eliminated
	}
	.iter()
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
