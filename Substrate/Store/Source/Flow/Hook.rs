//! # LibraryStore::Flow::Hook: reducers attached to table writes
//!
//! ## Contract
//!
//! - `Hook` rows `{ ID, Module, Table, Phase, Event, Reducer, Order }` MUST
//!   attach one reducer to a table write; `Phase` is `Before`/`After`, `Event`
//!   is `Write`/`Commit`.
//! - `Attached(Store, Table, Phase)` MUST return hooks ordered by `Order` then
//!   `ID`; `Dispatch` MUST run each through `Reducer::Run` with a depth guard.
//! - A hook without an id, module, table or reducer, or an unknown phase/event,
//!   MUST be refused at write; recursion deeper than four dispatches MUST stop
//!   and return the hooks run so far.
//!
//! ## Limits
//!
//! - Binding only; reducers are the transactions and `Family::Write_Rows`
//!   invokes the dispatcher.
//! - Extensions plug in by declaring a row, not by editing a writer.

Family! {

	Hook,

	Schema: "Land.Knowledge.Hook/dev",

	Table: Tabular::Storage::Table::Model::Boundary::Hook::Const,

	Title: "Hooks",

	Projection: "hooks",

	Key_Mode: Summary,

	Field {
		/// The hook id (`Module/Table/Reducer`).
		ID: String,

		/// The extension module that owns the hook.
		Module: String,

		/// The family whose writes trigger the hook.
		Table: String,

		/// `Before` | `After`.
		Phase: String,

		/// `Write` | `Commit`.
		Event: String,

		/// The `Reducer` id the hook runs.
		Reducer: String,

		/// The dispatch order among hooks of the same table and phase.
		Order: u32,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Module.is_empty()

			|| Each.Table.is_empty()

			|| Each.Reducer.is_empty()

		{
			return Err(String::from(
				"a hook needs an id, a module, a table and a reducer",
			));
		}

		if Each.Phase != "Before" && Each.Phase != "After" {
			return Err(format!(
				"a hook phase is Before or After (got `{}`)",

				Each.Phase
			));
		}

		if Each.Event != "Write" && Each.Event != "Commit" {
			return Err(format!(
				"a hook event is Write or Commit (got `{}`)",

				Each.Event
			));
		}

		Ok(())
	},

	Message: "every hook names its id, module, table, phase, event, reducer and order",
}

#[path = "Hook/Attached.rs"]
pub mod Attached;

#[path = "Hook/Limit.rs"]
pub mod Limit;

#[path = "Hook/Dispatch.rs"]
pub mod Dispatch;

thread_local! {
	static Depth:std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

