//! # LibraryStore::Build::Plan: derivation plans, held as records (no JSON file)
//!
//! ## Contract
//!
//! - `Plan` rows MUST carry name, schema, revision, text, digest, and
//!   derivation; the text is what the generator reads and the digest pins it.
//! - A plan without an id or text MUST be refused at write.
//! - A row that does not decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - Plans are facts in redb; no committed JSON plan file can drift from them.
//! - Declaration only; the generator reads the row.

Family! {

	Plan,

	Schema: "Land.Knowledge.Plan/dev",

	Table: Tabular::Storage::Table::Structure::Flow::Plan::Const,

	Title: "Plans",

	Projection: "plans",

	Visibility: Internal,

	Append: true,

	Field {
		ID: String,

		Schema: String,

		Revision: String,

		Text: String,

		Digest: String,

		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Text.is_empty() {
			return Err(String::from("a plan needs an id and a text"));
		}

		Ok(())
	},

	Message: "every plan names its id, schema, revision, text, digest and derivation",
}

/// Ingest a plan file into the store: read the text, digest it, upsert the row.
pub fn Ingest(
	Store: &Path,

	ID: &str,

	File: &Path,

	Revision: &str,

	Derivation: &str,
) -> Result<usize, String> {
	let Text = S!(Context(std::fs::read_to_string(File), File.display()))?;

	let Digest = Projective::File::Digest_Of::Fn(&Text);

	Write(
		Store,
		&[Type {
			Derivation: Derivation.to_string(),

			Digest,

			ID: ID.to_string(),

			Revision: Revision.to_string(),

			Schema: String::from("Land.BehaviouralIR/0"),

			Text,
		}],
	)
}

use std::path::Path;
