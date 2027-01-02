//! # LibraryStore::Projection::Listener::Batch: the updates committed after `After`: one `Update` per commit that wrote a watched table, naming every listener whose table changed (deduped, sorted)

/// The updates committed after `After`: one `Update` per commit that wrote a
/// watched table, naming every listener whose table changed (deduped,
/// sorted). Commits that touch no watched table yield no update.
pub fn Fn(Store: &std::path::Path, After: u64) -> Result<Vec<Update>, String> {
	let Listeners = Read(Store)?;

	let mut Out: Vec<Update> = Vec::new();

	for Step in crate::Flow::Stream::Since::Fn(Store, After)? {
		let mut Hit: Vec<String> = Vec::new();

		for Each in &Listeners {
			if Step.Table.iter().any(|Table| *Table == Each.Table)
				&& !Hit.contains(&Each.ID)
			{
				Hit.push(Each.ID.clone());
			}
		}

		if Hit.is_empty() {
			continue;
		}

		Hit.sort();

		Out.push(Update {
			Listeners: Hit,
			Reducer: Step.Reducer,
			Seq: Step.Seq,
		});
	}

	Ok(Out)
}

use super::*;
