//! # LibraryStore::Projection::View::Refresh_For: recompute every view reading one of `Table` (the changed tables of a commit, e.g. `Fanout::Plan`), each view once, ordered by `ID`

/// Recompute every view reading one of `Table` (the changed tables of a
/// commit, e.g. `Fanout::Plan`), each view once, ordered by `ID`.
pub fn Fn(
	Store: &std::path::Path,

	Table: &[String],
) -> Result<Vec<Snapshot>, String> {
	let mut Out: Vec<Snapshot> = Vec::new();

	let Family_Snapshot = crate::Foundation::Family::Snapshot::Fn(Store)?;

	for One in Table {
		for Each in Reading::Fn(Store, One)? {
			if Out.iter().any(|Seen| Seen.ID == Each.ID) {
				continue;
			}

			Out.push(Snapshot_Of::From_Snapshot(&Family_Snapshot, &Each)?);
		}
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
