//! # Store::Tool: an admitted, reusable mining or review tool
//!
//! ## What this is
//!
//! `Tool` rows: `{ Id, Digest, Reads, Writes, Gate }` - a helper that was
//! admitted as reusable: its content digest, the tables it reads and writes,
//! and the gate that proved it replayable. A caller discovers admitted tools
//! from this table instead of rewriting them.
//!
//! Declared through `Family!` (`Projection: "tools"`).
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
//! - A tool without its gate proof: not admitted, so no caller discovers it
//!   as reusable.

Family! {

	Tool,

	Schema: "Land.Knowledge.Tool/dev",

	Table: Tool,

	Title: "Tools",

	Projection: "tools",

	Fields {
		Id: String,

		Digest: String,

		Reads: Vec<String>,

		Writes: Vec<String>,

		Gate: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Digest.is_empty() || Each.Gate.is_empty() {
			return Err(String::from(
				"a tool needs an id, a content digest and a gate",
			));
		}

		Ok(())
	},

	Message: "every tool names its id, digest, reads, writes and gate",
}
