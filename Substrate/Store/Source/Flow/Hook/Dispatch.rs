//! # LibraryStore::Flow::Hook::Dispatch: run every hook attached to `(Table, Phase)` in order through `Reducer::Run`

/// Run every hook attached to `(Table, Phase)` in order through
/// `Reducer::Run`. Returns `(Hook.ID, reducer output)` for each hook that ran.
pub fn Fn(
	Store: &std::path::Path,

	Table: &str,

	Phase: &str,
) -> Result<Vec<(String, String)>, String> {
	let At = Depth.with(|Each| Each.get());

	if At >= Limit::Const {
		return Ok(Vec::new());
	}

	let Hooks = Attached::Fn(Store, Table, Phase)?;

	if Hooks.is_empty() {
		return Ok(Vec::new());
	}

	Depth.with(|Each| Each.set(At + 1));

	let Outcome = Hooks
		.into_iter()
		.map(|Each| {
			crate::Flow::Reducer::Run(Store, &Each.Reducer)
				.map(|Text| (Each.ID, Text))
		})
		.collect::<Result<Vec<_>, _>>();

	Depth.with(|Each| Each.set(At));

	Outcome
}

use super::*;
