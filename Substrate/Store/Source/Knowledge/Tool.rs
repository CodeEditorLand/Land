//! # LibraryStore::Knowledge::Tool: an admitted, reusable mining or review tool
//!
//! ## Contract
//!
//! - `Tool` rows `{ ID, Digest, Reads, Writes, Gate }` MUST record content
//!   digest, tables read/written, and the replay gate.
//! - Rows MUST be declared through `Family!` (`Projection: "tools"`); a row not
//!   matching the declared fields MUST be refused at write.
//! - A tool without its gate proof MUST NOT be admitted or discovered as
//!   reusable.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - No caller re-declares the row shape, table or projection.

Family! {

	Tool,

	Schema: "Land.Knowledge.Tool/dev",

	Table: Tabular::Storage::Table::Contract::Capability::Tool::Const,

	Title: "Tools",

	Projection: "tools",

	Field {
		ID: String,

		Digest: String,

		Reads: Vec<String>,

		Writes: Vec<String>,

		Gate: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Digest.is_empty() || Each.Gate.is_empty() {
			return Err(String::from(
				"a tool needs an id, a content digest and a gate",
			));
		}

		Ok(())
	},

	Message: "every tool names its id, digest, reads, writes and gate",
}
