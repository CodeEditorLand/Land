//! # LibraryStore::Projection::View::Snapshot_Of: recompute one view's snapshot from an already-open family read snapshot

pub(super) fn Fn(
	Store: &std::path::Path,

	Each: &Type,
) -> Result<Snapshot, String> {
	let Family_Snapshot = crate::Foundation::Family::Snapshot::Fn(Store)?;

	From_Snapshot(&Family_Snapshot, Each)
}

/// Recompute one view's snapshot from an already-open family read snapshot.
pub(super) fn From_Snapshot(
	Family_Snapshot: &crate::Foundation::Family::Snapshot::FamilySnapshotType,

	Each: &Type,
) -> Result<Snapshot, String> {
	let Known: Vec<String> = crate::Foundation::Family::All::Fn()
		.iter()
		.map(|One| One.Name())
		.collect();

	let mut Reads: Vec<(String, String)> = Vec::new();

	for Table in &Each.Reads {
		S!(Guard(
			Known.iter().any(|Name| Name == Table),
			format!("view `{}` reads `{Table}`, which no family owns", Each.ID)
		));

		let Digest = Family_Snapshot.Digest(Table)?;

		Reads.push((Table.clone(), Digest));
	}

	let Joined = Reads
		.iter()
		.map(|(Table, Digest)| format!("{Table}:{Digest}"))
		.collect::<Vec<String>>()
		.join("\n");

	Ok(Snapshot {
		Digest: Projective::File::Digest_Of::Fn(&Joined),
		ID: Each.ID.clone(),
		Reads,
	})
}

use super::*;
