//! # Store::Schema: the declarations VSCode's source makes, as typed contracts
//!
//! ## What this is
//!
//! The `Schema` table: one record per TypeScript declaration (interface, type
//! alias, class, enum) in the pinned upstream source - its name, kind, module,
//! line, file digest, side, its members (name + signature text) and its holes
//! (types this derivation cannot resolve yet, named with what is expected).
//!
//! ## Why it exists
//!
//! Boundaries, traits and typed holes need the declaration surface, not just
//! the service ids. The record is evidence (module, line, digest, signature
//! text) and model (kind, members, holes) together; a hole is explicit and
//! blocking, never a guess.
//!
//! ## What it refuses
//!
//! - A declaration without a name or module: refused at derivation.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableDatabase;
use serde::{Deserialize, Serialize};

use crate::Table;

/// One member of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
	pub Name:String,

	/// `method` | `property` | `call` | `construct` | `index` | `enum`.
	pub Kind:String,

	/// The signature as source text (whitespace-normalised), the evidence.
	pub Signature:String,
}

/// A type the derivation could not resolve yet: named, with what is expected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hole {
	pub Expected:String,

	pub Text:String,
}

crate::Family! {
	Schema,
	Schema: "Land.Knowledge.Schema/dev",
	Table: Schema,
	Title: "Schemas",
	Projection: "schemas",
	Keys: Summary,
	Fields {
		/// `module#Name`.
		Id: String,
		/// `interface` | `type` | `class` | `enum`.
		Kind: String,
		Name: String,
		Module: String,
		Line: Option<u32>,
		SourceSha256: Option<String>,
		/// `browser` | `node` | `both` | `unknown`.
		Side: String,
		/// Heritage names (`extends` / `implements`), as written.
		Extends: Vec<String>,
		Members: Vec<Member>,
		Holes: Vec<Hole>,
		Derivation: String,
	},
	Key: |Each: &Type| Each.Id.clone(),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() {
			return Err(String::from("a schema needs an id"));
		}

		Ok(())
	},
	Message: "every schema names its id, kind, name, module, members, holes and derivation",
}

/// Replace the schema table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store:&Path,

	Schemas:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Schemas)?;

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
