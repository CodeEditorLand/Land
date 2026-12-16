//! # Store::ExtensionPoint: declared extension points
//!
//! ## What this is
//!
//! `ExtensionPoint` rows: `{ Id, Owner, Module, Line }` - one row per
//! extension point a module registers, naming the owner and the declaration
//! site as evidence.
//!
//! Declared through `Family!` (`Projection: "extensionpoints"`, `Keys:
//! Summary`).
//!
//! ## What it refuses
//!
//! - An extension point without an id or owner.

crate::Family! {

	ExtensionPoint,

	Schema: "Land.Knowledge.ExtensionPoint/dev",

	Table: ExtensionPoint,

	Title: "ExtensionPoints",

	Projection: "extensionpoints",

	Keys: Summary,

	Fields {
		Id: String,

		Owner: String,

		Module: String,

		Line: Option<u32>,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Owner.is_empty() {
			return Err(String::from("an extension point needs an id and an owner"));
		}

		Ok(())
	},

	Message: "every extension point names its id, owner, module and line",
}

/// Replace the extension-point table with the records one derivation produced
/// and record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&std::path::Path,

	Rows:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Rows)?;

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
			.open_table(crate::Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			crate::Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write_Txn.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Count)
}
