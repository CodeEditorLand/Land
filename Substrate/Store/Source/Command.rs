//! # Store::Command: the commands the source registers, in the store
//!
//! ## Contract
//!
//! - `Command` rows MUST record one `registerCommand('id', ...)` call: id,
//!   module, line, file digest and side.
//! - A command without a string-literal id MUST be refused; a row that does not
//!   decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - Derived from source; the coverage check compares the table against source.
//! - No hand-written command list.

use std::path::Path;

use crate::Table;

Family! {

	Command,

	Schema: "Land.Knowledge.Command/dev",

	Table: Command,

	Title: "Commands",

	Projection: "commands",

	Key_Mode: Summary,

	Field {
		/// The command id (`registerCommand('workbench.action...')`).
		Id: String,

		Module: String,

		Line: Option<u32>,

		SourceSha256: Option<String>,

		Side: String,

		Derivation: String,
	},

	Key: |Each: &Type| format!("{}@{}", Each.Id, Each.Module),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() {
			return Err(String::from("a command needs an id"));
		}

		Ok(())
	},

	Message: "every command names its id, module, side and derivation",
}

/// Replace the command table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&Path,

	Commands:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Commands)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = S!(Try(Inner.begin_write()))?;

	{
		let Metadata = serde_json::json!({
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Schema":SCHEMA,
			"Scope":"global",
			"Skipped":Skipped,
		});

		let MetadataBytes = S!(Try(serde_json::to_vec(&Metadata)))?;

		let mut Meta = S!(Try(Write_Txn.open_table(Table::Metadata)))?;

		S!(Try(Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)))?;
	}

	S!(Try(Write_Txn.commit()))?;

	Ok(Count)
}
