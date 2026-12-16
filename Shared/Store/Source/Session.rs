//! # Store::Session: one recorded REPL session
//!
//! ## What this is
//!
//! `Session` rows: `{ Id, Started, Ended, Revision, Selection }` - one REPL
//! session over the store, naming its start/end text, the revision and the
//! selection it ran under. The turns it recorded are `Turn` rows.
//!
//! Declared through `Family!` (`Projection: "sessions"`).

crate::Family! {
	Session,
	Schema: "Land.Knowledge.Session/dev",
	Table: Session,
	Title: "Sessions",
	Projection: "sessions",
	Fields {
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
