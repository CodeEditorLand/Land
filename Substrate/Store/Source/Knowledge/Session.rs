//! # LibraryStore::Knowledge::Session: one recorded Console session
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

	Table: Tabular::Storage::Table::Contract::Fact::Session::Const,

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

#[path = "Session/Ensure.rs"]
pub mod Ensure;

#[path = "Session/Finish.rs"]
pub mod Finish;

