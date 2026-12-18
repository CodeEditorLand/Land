//! # Store::Schema: the declarations VSCode's source makes, as typed contracts
//!
//! ## Contract
//!
//! - `Schema` rows MUST record one TypeScript declaration: name, kind, module,
//!   line, file digest, side, members (name + signature) and holes (unresolved
//!   types with expectations).
//! - A declaration without a name or module MUST be refused at derivation; a
//!   row that does not decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - A hole is explicit and blocking, never a guess.
//! - Evidence and model together; no separate declaration list.

use std::path::Path;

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

Family! {

	Schema,

	Schema: "Land.Knowledge.Schema/dev",

	Table: Schema,

	Title: "Schemas",

	Projection: "schemas",

	Key_Mode: Summary,

	Field {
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

	let Write_Txn = S!(Try(Inner.begin_write()))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
			"Scanned":Scanned,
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
