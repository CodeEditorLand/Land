//! # LibraryStore::Flow::Fanout::Last_Written

use super::*;

/// The tables written by the last committed transaction, read back from the
/// `Commitlog` row with the highest `Seq`.
pub fn Fn(Store:&Path) -> Result<Vec<String>, String> {
	let Row = crate::Flow::Commitlog::Read(Store)?;

	let Last = S!(Let_Some(Row.iter().max_by_key(|Each| Each.Seq), Last, {
		return Ok(Vec::new());
	}));

	let Out:Vec<String> = Table_Of::Fn(&Last.Writes);

	Ok(Out)
}
