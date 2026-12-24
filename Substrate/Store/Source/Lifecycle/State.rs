//! # LibraryStore::Lifecycle::State: the state of one document (or other family instance)
//!
//! ## Contract
//!
//! - `State` rows `{ Family, ID, Version, ContentDigest, Dirty, Readonly,
//!   Orphaned, Encoding, LanguageID }` MUST hold one row per live instance of a
//!   state family.
//! - Rows MUST be declared through `Family!` (`Key_Mode: Summary`) and derived
//!   by the document-state replay.
//! - A state without a family, id or content digest MUST be refused.
//!
//! ## Limits
//!
//! - Derived rows only; `State::Replay::Fn` derives them and the caller owns
//!   writes.
//! - For `Family: "Document"` this is the edit-flow state the text-file events
//!   describe.

#[path = "State/Apply.rs"]
pub mod Apply;

#[path = "State/Replay.rs"]
pub mod Replay;

#[path = "State/Step.rs"]
pub mod Step;

Family! {

	State,

	Schema: "Land.Knowledge.State/dev",

	Table: Tabular::Storage::Table::Model::State::State::Const,

	Title: "States",

	Projection: "states",

	Key_Mode: Summary,

	Field {
		Family: String,

		ID: String,

		Version: i64,

		ContentDigest: String,

		Dirty: bool,

		Readonly: bool,

		Orphaned: bool,

		Encoding: String,

		LanguageID: String,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Family, Each.ID),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Family.is_empty()

			|| Each.ID.is_empty()

			|| Each.ContentDigest.is_empty()

		{
			return Err(String::from(
				"a state needs a family, an id and a content digest",
			));
		}

		Ok(())
	},

	Message: "every state has a family, an id and a content digest",
}
