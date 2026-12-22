//! # LibraryStore::Schema: the declarations VSCode's source makes, as typed contracts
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

use Tabular::Table;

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
		ID: String,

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

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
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

	crate::Family::Write_With(
		Store, Schemas, SCHEMA, Scanned, Skipped, Derivation, Projection, Write,
	)
}
