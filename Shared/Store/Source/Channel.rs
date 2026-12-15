//! # Store::Channel: the IPC channels VSCode registers, in the store
//!
//! ## What this is
//!
//! The `Channel` table: one record per registered channel in the pinned
//! upstream source
//! - the channel id, the handler expression, the service the handler is built
//!   from
//! (when one is named), the module, line, file digest and side. The
//! registration mechanism is the producer's knowledge and is passed in with the
//! write.
//!
//! ## Why it exists
//!
//! The IPC component (Mountain's `Track`/`Vine`/`Cocoon` bridge) needs to know
//! what channels VSCode registers and which service each one exposes. That map
//! is in the source; deriving it here replaces the hand-written bridge list
//! with a record.
//!
//! ## What it refuses
//!
//! - A channel without an id: refused at derivation, never stored blank.
//! - A partial write: rows and the projection's metadata are replaced in one
//!   transaction.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableDatabase;

use crate::Table;

crate::Family! {
	Channel,
	Schema: "Land.Knowledge.Channel/dev",
	Table: Channel,
	Title: "Channels",
	Projection: "channels",
	Keys: Summary,
	Fields {
		/// The channel id (`registerChannel('id', ...)`).
		Id: String,
		/// The handler expression, as source text (trimmed) - the evidence for the
		/// id.
		Target: String,
		/// The service the handler is built from, or empty when the handler names
		/// none.
		Service: String,
		/// The tree-relative module that registers it.
		Module: String,
		/// The line of the registration, as evidence; `None` when unknown.
		Line: Option<u32>,
		/// The SHA-256 of the declaring file, as evidence; `None` when unknown.
		SourceSha256: Option<String>,
		/// Where it runs: `node`, `browser`, `both`, or `unknown`.
		Side: String,
		/// What produced this record.
		Derivation: String,
	},
	Key: |Each: &Type| format!("{}@{}", Each.Id, Each.Module),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() {
			return Err(String::from("a channel needs an id"));
		}

		Ok(())
	},
	Message: "every channel names its id, target, service, module, side and derivation",
}

/// Replace the channel table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&Path,

	Channels:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Channels)?;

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
