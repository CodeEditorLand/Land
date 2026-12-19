//! # Store::ExtensionPoint: declared extension points
//!
//! ## Contract
//!
//! - `ExtensionPoint` rows `{ Id, Owner, Module, Line }` MUST record one
//!   registered extension point with owner and declaration site.
//! - Rows MUST be declared through `Family!` (`Projection: "extensionpoints"`,
//!   `Key_Mode: Summary`); an extension point without id or owner MUST be
//!   refused.
//!
//! ## Limits
//!
//! - Declaration only; evidence is the declaration site.
//! - No second extension-point registry.

Family! {

	ExtensionPoint,

	Schema: "Land.Knowledge.ExtensionPoint/dev",

	Table: ExtensionPoint,

	Title: "ExtensionPoints",

	Projection: "extensionpoints",

	Key_Mode: Summary,

	Field {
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

	Row:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Row)?;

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

		let mut Meta = S!(Try(Write_Txn.open_table(crate::Table::Metadata)))?;

		S!(Try(Meta.insert(
			crate::Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)))?;
	}

	S!(Try(Write_Txn.commit()))?;

	Ok(Count)
}
