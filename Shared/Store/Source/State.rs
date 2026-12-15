//! # Store::State: the state of one document (or other family instance)
//!
//! ## What this is
//!
//! `State` rows: `{ Family, Id, Version, ContentDigest, Dirty, Readonly,
//! Orphaned, Encoding, LanguageId }` - one row per live instance of a state
//! family. For `Family: "Document"` it is the edit-flow state the VSCode
//! `textfiles.ts` / `textModel.ts` events describe: the version, the digest of
//! the content, and the dirty / readonly / orphaned flags.
//!
//! Declared through `Family!` (`Keys: Summary`); rows are derived and written
//! by the document-state replay (SPIKE-DocumentState).
//!
//! ## What it refuses
//!
//! - A state without a family, an id or a content digest.

crate::Family! {
	State,
	Schema: "Land.Knowledge.State/dev",
	Table: State,
	Title: "States",
	Keys: Summary,
	Fields {
		Family: String,
		Id: String,
		Version: i64,
		ContentDigest: String,
		Dirty: bool,
		Readonly: bool,
		Orphaned: bool,
		Encoding: String,
		LanguageId: String,
	},
	Key: |Each: &Type| format!("{}/{}", Each.Family, Each.Id),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Family.is_empty()
			|| Each.Id.is_empty()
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
