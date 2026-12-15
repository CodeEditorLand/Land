//! # Store::Proxy: the extension-host RPC proxies VSCode declares, in the store
//!
//! ## What this is
//!
//! The `Proxy` table: one record per `createProxyIdentifier<Shape>('Name')`
//! declaration in the pinned upstream source - the proxy name, the shape
//! interface it names, the module, line, file digest and side.
//!
//! ## Why it exists
//!
//! The extension-host RPC surface (ext host <-> main thread) is what
//! `Vine.proto` and the IPC component mirror. Deriving the 173 proxy
//! identifiers from source replaces hand-written lists and lets a coverage
//! check compare the proto against the source.
//!
//! ## What it refuses
//!
//! - A proxy without a name: refused at derivation.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableDatabase;

use crate::Table;

crate::Family! {
	Proxy,
	Schema: "Land.Knowledge.Proxy/dev",
	Table: Proxy,
	Title: "Proxies",
	Projection: "proxies",
	Keys: Summary,
	Fields {
		/// The proxy name (`createProxyIdentifier('MainThreadX')`).
		Id: String,
		/// The shape interface named in the type argument, or empty when absent.
		Interface: String,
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
			return Err(String::from("a proxy needs an id"));
		}

		Ok(())
	},
	Message: "every proxy names its id, interface, module, side and derivation",
}

/// Replace the proxy table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&Path,

	Proxies:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Proxies)?;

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
