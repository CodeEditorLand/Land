//! # LibraryStore::Flow::Reduction::Latest: the latest sequence number for one reducer (0 when it has no reduction)

/// The latest sequence number for one reducer (0 when it has no reduction).
pub fn Fn(Store: &Path, Reducer: &str) -> Result<u64, String> {
	let Row = S!(Read(Store) |> Default);

	Ok(S!(Or(
		Row.iter()
			.filter(|Each| Each.Reducer == Reducer)
			.map(|Each| Each.Seq)
			.max(),
		0
	)))
}

use super::*;
