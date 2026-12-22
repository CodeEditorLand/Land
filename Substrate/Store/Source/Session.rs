//! # LibraryStore::Session: one recorded Console session
//!
//! ## Contract
//!
//! - `Session` rows `{ ID, Started, Ended, Revision, Selection }` MUST record
//!   one Console session over the store, naming start/end, revision and
//!   selection.
//! - Rows MUST be declared through `Family!` (`Projection: "sessions"`); a row
//!   not matching declared fields MUST be refused at write.
//! - The turns a session recorded MUST be `Turn` rows.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - No second session log.

Family! {

	Session,

	Schema: "Land.Knowledge.Session/dev",

	Table: Session,

	Title: "Sessions",

	Projection: "sessions",

	Key_Mode: None,

	Append: true,

	Field {
		ID: String,

		Started: String,

		Ended: String,

		Revision: String,

		Selection: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Started.is_empty() {
			return Err(String::from("a session needs an id and a start"));
		}

		Ok(())
	},

	Message: "every session names its id, start, end, revision and selection",
}

/// Ensure a session row exists (idempotent); returns the row.
pub fn Ensure(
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

/// Mark a session finished with its end text; a missing session is ignored.
/// One row is written (the table is append-mode), not the whole transcript.
pub fn Finish(
	Store:&std::path::Path,

	ID:&str,

	Ended:&str,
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
