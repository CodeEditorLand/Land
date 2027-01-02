//! # LibraryStore::Flow::Reduction::Append: append a reduction if its output digest changed; returns the new sequence number

/// Append a reduction if its output digest changed; returns the new sequence
/// number.
pub fn Fn(
	Store: &Path,

	Reducer: &str,

	Output_Digest: &str,

	Touches: &[String],
) -> Result<Option<u64>, String> {
	if Reducer.is_empty() {
		return Err(String::from("a reduction needs a reducer id"));
	}

	let Existing = S!(Read(Store) |> Default);

	let Last = Existing
		.iter()
		.filter(|Each| Each.Reducer == Reducer)
		.max_by_key(|Each| Each.Seq);

	if let Some(Before) = Last {
		if Before.Output_Digest == Output_Digest {
			return Ok(None);
		}
	}

	let Seq = S!(Or_Map(Last, |Each| Each.Seq + 1, 1));

	Write(
		Store,
		&[Type {
			Output_Digest: Output_Digest.to_string(),

			Reducer: Reducer.to_string(),

			Seq,

			Touches: Touches.to_vec(),
		}],
	)?;

	Ok(Some(Seq))
}

use super::*;
