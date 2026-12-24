//! # LibraryStore::Runtime::Policy: the dependency policy the repository authors
//!
//! ## Contract
//!
//! - `Policy` rows `{ ID, Version, Mode, Roots, Digest }` record the authored
//!   policy as one fact (`ID: "Policy"`), including the SHA-256 of its text.
//! - Rows MUST be declared through `Family!` (`Projection: "policies"`,
//!   `Key_Mode: Summary`).
//!
//! ## Limits
//!
//! - `Policy.json` is retired: nothing in this crate derives a row from it any
//!   more; the table is empty unless a writer records a row.
//!
//! Because: the authored policy file was removed from the tree, and a check
//! that re-derived from it could only ever report a mismatch.

Family! {

	Policy,

	Schema: "Land.Knowledge.Policy/dev",

	Table: Tabular::Storage::Table::Model::Policy::Policy::Const,

	Title: "Policy",

	Projection: "policies",

	Key_Mode: Summary,

	Field {
		ID: String,

		Version: u32,

		Mode: String,

		Roots: Vec<String>,

		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Digest.is_empty() {
			return Err(String::from("a policy row needs an id and a digest"));
		}

		Ok(())
	},

	Message: "every policy row names its id, version, mode, roots and digest",
}
