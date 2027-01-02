//! # LibraryStore::Flow::Stream::Since: the steps committed after `After`, ordered by `Seq`

/// The steps committed after `After`, ordered by `Seq`.
pub fn Fn(Store: &Path, After: u64) -> Result<Vec<Step>, String> {
	if !Store.exists() {
		return Ok(Vec::new());
	}

	let mut Out: Vec<Step> = Vec::new();

	for Row in crate::Flow::Commitlog::Read(Store)? {
		if Row.Seq <= After {
			continue;
		}

		let Table = crate::Flow::Fanout::Table_Of::Fn(&Row.Writes);

		let Plan = crate::Flow::Fanout::Plan::Fn(Store, &Table)?;

		Out.push(Step {
			Hooks: Plan.Hooks,
			Reducer: S!(Row.Reducer.clone() |> Default),
			Seq: Row.Seq,
			Table,
			Views: Plan.Views,
		});
	}

	Out.sort_by_key(|Each| Each.Seq);

	Ok(Out)
}

use super::*;
