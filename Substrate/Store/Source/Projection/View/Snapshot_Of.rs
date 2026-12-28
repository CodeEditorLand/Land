//! # LibraryStore::Projection::View::Snapshot_Of

pub(super) fn Fn(
	Store:&std::path::Path,

	Each:&Type,
) -> Result<Snapshot, String> {

	let Known:Vec<&str> = crate::Foundation::Family::All::Fn()
		.iter()
		.map(|One| One.Name)
		.collect();

	let mut Reads:Vec<(String, String)> = Vec::new();

	for Table in &Each.Reads {
		S!(Guard(
			Known.iter().any(|Name| *Name == Table.as_str()),

			format!("view `{}` reads `{Table}`, which no family owns", Each.ID)
		));

		let Digest = crate::Foundation::Family::Table_Digest::Fn(Store, Table)?;

		Reads.push((Table.clone(), Digest));
	}

	let Joined = Reads
		.iter()
		.map(|(Table, Digest)| format!("{Table}:{Digest}"))
		.collect::<Vec<String>>()
		.join("\n");

	Ok(Snapshot {
		Digest:Projective::File::Digest_Of::Fn(&Joined),
		ID:Each.ID.clone(),
		Reads,
	})
}

use super::*;
