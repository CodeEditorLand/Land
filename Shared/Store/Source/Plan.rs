//! # Store::Plan: derivation plans, held as records (no JSON file)
//!
//! ## What this is
//!
//! The `Plan` table: a named derivation plan (e.g. `Editor`), its schema,
//! revision, text, digest and derivation. The text is what the generator reads;
//! the digest pins it; the row replaces a committed plan file.
//!
//! ## Why it exists
//!
//! Mountain's `Plan/Editor.json` was a JSON plan file read by its build script
//! - the last JSON plan in the tree. A plan is a fact like any other: it lives
//! in redb and the build script reads it from the store, so no JSON file can
//! drift from the facts.
//!
//! ## What it refuses
//!
//! - A plan without an id or text: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

crate::Family! {

	Plan,

	Schema: "Land.Knowledge.Plan/dev",

	Table: Plan,

	Title: "Plans",

	Projection: "plans",

	Append: true,

	Fields {
		Id: String,

		Schema: String,

		Revision: String,

		Text: String,

		Digest: String,

		Derivation: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Text.is_empty() {
			return Err(String::from("a plan needs an id and a text"));
		}

		Ok(())
	},

	Message: "every plan names its id, schema, revision, text, digest and derivation",
}

/// Ingest a plan file into the store: read the text, digest it, upsert the row.
pub fn Ingest(
	Store:&Path,

	Id:&str,

	File:&Path,

	Revision:&str,

	Derivation:&str,
) -> Result<usize, String> {
	let Text = std::fs::read_to_string(File)
		.map_err(|Each| format!("{}: {Each}", File.display()))?;

	let Digest = crate::Model::Digest_Of(&Text);

	Write(
		Store,
		&[Type {
			Id:Id.to_string(),

			Schema:String::from("Land.BehaviouralIR/0"),

			Revision:Revision.to_string(),

			Text,

			Digest,

			Derivation:Derivation.to_string(),
		}],
	)
}
