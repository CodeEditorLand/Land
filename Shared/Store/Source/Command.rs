//! # Store::Command: the commands the source registers, in the store
//!
//! ## What this is
//!
//! The `Command` table: one record per `registerCommand('id', ...)` call in the
//! pinned upstream source - the command id, module, line, file digest and side.
//!
//! ## Why it exists
//!
//! Commands are part of the capability surface an Element (or a variant build)
//! must keep, route or explicitly decide. Deriving them from source replaces
//! hand-written lists and lets a coverage check compare the command table
//! against the source.
//!
//! ## What it refuses
//!
//! - A command without a string-literal id: not a declared command.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableDatabase;

use crate::Table;

crate::Family! {
	Command,
	Schema: "Land.Knowledge.Command/dev",
	Table: Command,
	Title: "Commands",
	Projection: "commands",
	Keys: Summary,
	Fields {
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

	let Write_Txn = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
			"Skipped":Skipped,
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write_Txn
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write_Txn.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Count)
}
