//! # LibraryStore::Knowledge::Session::Ensure

/// Ensure a session row exists (idempotent); returns the row.
pub fn Fn(
	Store:&std::path::Path,

	ID:&str,

	Started:&str,

	Revision:&str,

	Selection:&str,
) -> Result<Type, String> {
	let Row = S!(Read(Store) |> Default);

	if let Some(One) = Row.iter().find(|Each| Each.ID == ID) {
		return Ok(One.clone());
	}

	let One = Type {
		Ended:String::new(),

		ID:ID.to_string(),

		Revision:Revision.to_string(),

		Selection:Selection.to_string(),

		Started:Started.to_string(),
	};

	Write(Store, &[One.clone()])?;

	Ok(One)
}

use super::*;
