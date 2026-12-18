//! # Store::Hook: reducers attached to table writes
//!
//! ## What this is
//!
//! `Hook` rows: `{ Id, Module, Table, Phase, Event, Reducer, Order }` - one
//! record per reducer attached to a table write. `Phase` is `Before` or
//! `After`, `Event` is `Write` or `Commit`, and `Reducer` names a row in the
//! `Reducer` table. `Attached(Store, Table, Phase)` returns the hooks for one
//! table and phase ordered by `Order` then `Id`; `Dispatch` runs each through
//! `Reducer::Run` with a depth guard so a hook that writes a table with hooks
//! cannot recurse without bound.
//!
//! ## Why it exists
//!
//! The reducers are the transactions; nothing attached them to the moment a
//! table changes. The hook table is that binding: `Family::Write_Rows` reads
//! the hooks for the family it just wrote (`After`, `Write`) and runs them
//! through the one dispatcher, so an extension plugs into the store by
//! declaring a row instead of editing a writer.
//!
//! ## What it refuses
//!
//! - A hook without an id, module, table or reducer: refused at write.
//! - A phase other than `Before` / `After` or an event other than `Write` /
//!   `Commit`: refused at write.
//! - Recursion deeper than four dispatches: stopped, returns the hooks run so
//!   far.

Family! {

	Hook,

	Schema: "Land.Knowledge.Hook/dev",

	Table: Hook,

	Title: "Hooks",

	Projection: "hooks",

	Key_Mode: Summary,

	Field {
		/// The hook id (`Module/Table/Reducer`).
		Id: String,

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

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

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

/// The hooks attached to one table and phase, ordered by `Order` then `Id`.
pub fn Attached(
	Store:&std::path::Path,

	Table:&str,

	Phase:&str,
) -> Result<Vec<Type>, String> {
	let mut Out:Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Table == Table && Each.Phase == Phase)
		.collect();

	crate::Family::Sort_By(&mut Out, |Each| (Each.Order, Each.Id.clone()));

	Ok(Out)
}

thread_local! {
	static Depth:std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The deepest dispatch allowed before a hook that writes a hooked table
/// stops instead of recursing without bound.
pub const Limit:u32 = 4;

/// Run every hook attached to `(Table, Phase)` in order through
/// `Reducer::Run`. Returns `(Hook.Id, reducer output)` for each hook that ran.
pub fn Dispatch(
	Store:&std::path::Path,

	Table:&str,

	Phase:&str,
) -> Result<Vec<(String, String)>, String> {
	let At = Depth.with(|Each| Each.get());

	if At >= Limit {
		return Ok(Vec::new());
	}

	let Hooks = Attached(Store, Table, Phase)?;

	if Hooks.is_empty() {
		return Ok(Vec::new());
	}

	Depth.with(|Each| Each.set(At + 1));

	let Outcome = Hooks
		.into_iter()
		.map(|Each| {
			crate::Reducer::Run(Store, &Each.Reducer)
				.map(|Text| (Each.Id, Text))
		})
		.collect::<Result<Vec<_>, _>>();

	Depth.with(|Each| Each.set(At));

	Outcome
}
