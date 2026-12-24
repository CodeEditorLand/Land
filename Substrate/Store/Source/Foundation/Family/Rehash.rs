//! # LibraryStore::Foundation::Family::Rehash

/// Recompute and record `Metadata/<Projection>/digest` for every non-empty
/// family, so a table written before its declaration carried a `Projection`
/// still gets its canonical digest.
pub fn Fn(Store:&Path) -> Result<usize, String> {
	let Families = All::Fn();

	let mut Digests:Vec<(String, String)> = Vec::new();

	for One in &Families {
		let Projection = S!(Let_Some(One.Projection, Projection, {
			continue;
		}));

		let Rows = (One.Count)(Store).unwrap_or(0);

		if Rows == 0 {
			continue;
		}

		let Digest = Table_Digest::Fn(Store, One.Name)?;

		Digests.push((Projection.to_string(), Digest));
	}

	if Digests.is_empty() {
		return Ok(0);
	}

	let Inner = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = S!(Try(Inner.begin_write()))?;

	{
		let mut Meta = S!(Try(Write.open_table(Tabular::Storage::Table::Foundation::Identity::Metadata::Const)))?;

		for (Projection, Digest) in &Digests {
			let Bytes = S!(Try(serde_json::to_vec(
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
