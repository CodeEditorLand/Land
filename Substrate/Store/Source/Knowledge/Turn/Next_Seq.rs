//! # LibraryStore::Knowledge::Turn::Next_Seq: the next sequence number for one session

/// The next sequence number for one session.
pub fn Fn(Store: &std::path::Path, Session: &str) -> Result<u64, String> {
	let Row = S!(Read(Store) |> Default);

	Ok(Row
		.iter()
		.filter(|Each| Each.Session == Session)
		.map(|Each| Each.Seq)
		.max()
		.unwrap_or(0)
		+ 1)
}

use super::*;
