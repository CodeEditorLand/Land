//! # LibraryStore::Foundation::Family::Rehash: recompute and record `Metadata/<Projection>/digest` for every non-empty family, so tables written before a `Projection` declaration still get a digest

/// Recompute and record `Metadata/<Projection>/digest` for every non-empty
/// family, so a table written before its declaration carried a `Projection`
/// still gets its canonical digest.
pub fn Fn(Store: &Path) -> Result<usize, String> {
	if !Store.is_file() {
		return Ok(0);
	}

	let Families = All::Fn();

	let Read_Snapshot = Snapshot::Fn(Store)?;

	let mut Digests: Vec<(String, String)> = Vec::new();

	for One in &Families {
		let Some(Projection) = One.Projection() else {
			continue;
		};

		let Name = One.Name();

		if Read_Snapshot.Count(&Name)? == 0 {
			continue;
		}

		Digests.push((Projection, Read_Snapshot.Digest(&Name)?));
	}

	drop(Read_Snapshot);

	if Digests.is_empty() {
		return Ok(0);
	}

	let Inner = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Meta = S!(Try(Write.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const
		)))?;

		for (Projection, Digest) in &Digests {
			let Bytes = S!(Try(crate::Foundation::Metadata::Encode(
				&format!("Metadata/{Projection}/digest"),
				&serde_json::json!({ "Digest": Digest })
			)))?;

			S!(Try(Meta.insert(
				format!("Metadata/{Projection}/digest").as_str(),
				Bytes.as_slice(),
			)))?;
		}
	}

	S!(Try(Write.commit()))?;

	Ok(Digests.len())
}

use super::*;
