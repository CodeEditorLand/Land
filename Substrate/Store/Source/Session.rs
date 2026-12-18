//! # Store::Session: one recorded Console session
//!
//! ## What this is
//!
//! `Session` rows: `{ Id, Started, Ended, Revision, Selection }` - one Console
//! session over the store, naming its start/end text, the revision and the
//! selection it ran under. The turns it recorded are `Turn` rows.
//!
//! Declared through `Family!` (`Projection: "sessions"`).
//!
//! ## Why it exists
//!
//! The row shape, table and projection are declared once here; `Family!`
//! derives the typed read/write surface so no caller re-declares them.
//!
//! ## What it refuses
//!
//! - A row that does not match the declared fields: refused at write by the
//!   generated `Family!` surface.

Family! {

	Session,

	Schema: "Land.Knowledge.Session/dev",

	Table: Session,

	Title: "Sessions",

	Projection: "sessions",

	Key_Mode: None,

	Append: true,

	Field {
		Id: String,

		Started: String,

		Ended: String,

		Revision: String,

		Selection: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Started.is_empty() {
			return Err(String::from("a session needs an id and a start"));
		}

		Ok(())
	},

	Message: "every session names its id, start, end, revision and selection",
}

/// Ensure a session row exists (idempotent); returns the row.
pub fn Ensure(
	Store:&std::path::Path,

	Id:&str,

	Started:&str,

	Revision:&str,

	Selection:&str,
) -> Result<Type, String> {
	let Rows = S!(Read(Store) |> Default);

	if let Some(One) = Rows.iter().find(|Each| Each.Id == Id) {
		return Ok(One.clone());
	}

	let One = Type {
		Id:Id.to_string(),

		Started:Started.to_string(),

		Ended:String::new(),

		Revision:Revision.to_string(),

		Selection:Selection.to_string(),
	};

	Write(Store, &[One.clone()])?;

	Ok(One)
}

/// Mark a session finished with its end text; a missing session is ignored.
/// One row is written (the table is append-mode), not the whole transcript.
pub fn Finish(
	Store:&std::path::Path,

	Id:&str,

	Ended:&str,
) -> Result<(), String> {
	let Rows = S!(Read(Store) |> Default);

	let One = S!(Let_Some(Rows.iter().find(|Each| Each.Id == Id), One, {
		return Ok(());
	}));

	let mut Updated = One.clone();

	Updated.Ended = Ended.to_string();

	Write(Store, &[Updated])?;

	Ok(())
}
