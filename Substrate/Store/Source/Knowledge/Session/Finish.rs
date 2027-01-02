//! # LibraryStore::Knowledge::Session::Finish: mark a session finished with its end text; a missing session is ignored

/// Mark a session finished with its end text; a missing session is ignored.
/// One row is written (the table is append-mode), not the whole transcript.
pub fn Fn(
	Store: &std::path::Path,

	ID: &str,

	Ended: &str,
) -> Result<(), String> {
	let Row = S!(Read(Store) |> Default);

	let One = S!(Let_Some(Row.iter().find(|Each| Each.ID == ID), One, {
		return Ok(());
	}));

	let mut Updated = One.clone();

	Updated.Ended = Ended.to_string();

	Write(Store, &[Updated])?;

	Ok(())
}

use super::*;
