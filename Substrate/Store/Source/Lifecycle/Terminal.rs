//! # LibraryStore::Lifecycle::Terminal: every place the process can end, modelled as a fact
//!
//! ## Contract
//!
//! - `Terminal` rows `{ ID, Owner, Kind, Trigger, Code, Cleanup, Gate }` MUST
//!   record one exit boundary; `Trigger` is the call-site `path:line`;
//!   `Cleanup` is the ordered funnel steps; rows MUST be declared through
//!   `Family!`.
//! - A terminal without owner, kind, trigger or gate, or an empty cleanup step,
//!   MUST be refused.
//!
//! ## Limits
//!
//! - `Every_Exit_Is_Modelled` refuses an unmodelled call site; one funnel
//!   (`Exit::Fn`) runs cleanup.
//! - Declaration only; `Terminal_Consistent` gates it.

Family! {

	Terminal,

	Schema: "Land.Knowledge.Terminal/dev",

	Table: Tabular::Storage::Table::Structure::Fault::Terminal::Const,

	Title: "Terminals",

	Projection: "terminals",

	Field {
		ID: String,

		Owner: String,

		Kind: String,

		Trigger: String,

		Code: String,

		Cleanup: Vec<String>,

		Gate: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Owner.is_empty()

			|| Each.Kind.is_empty()

			|| Each.Trigger.is_empty()

			|| Each.Gate.is_empty()

		{
			return Err(String::from(
				"a terminal needs an id, owner, kind, trigger and gate",
			));
		}

		if Each.Cleanup.iter().any(|Step| Step.is_empty()) {
			return Err(String::from(
				"a terminal cleanup step cannot be empty",
			));
		}

		Ok(())
	},

	Message: "every terminal has an id, owner, kind, trigger, code, gate and non-empty cleanup steps",
}

#[path = "Terminal/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Terminal/Row.rs"]
pub mod Row;

