//! # LibraryStore::Contract::Schema: the declarations VSCode's source makes, as typed contracts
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

/// One member of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
	pub Name: String,

	/// `method` | `property` | `call` | `construct` | `index` | `enum`.
	pub Kind: String,

	/// The signature as source text (whitespace-normalised), the evidence.
	pub Signature: String,
}

#[path = "Schema/Write_With.rs"]
pub mod Write_With;

#[path = "Schema/Hole.rs"]
pub mod Hole;

Family! {

	Schema,

	Schema: "Land.Knowledge.Schema/dev",

	Table: Tabular::Storage::Table::Contract::Service::Schema::Const,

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

		SourceSHA256: Option<String>,

		/// `browser` | `node` | `both` | `unknown`.
		Side: String,

		/// Heritage names (`extends` / `implements`), as written.
		Extends: Vec<String>,

		Members: Vec<Member>,

		Holes: Vec<Hole::SchemaHole>,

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

use std::path::Path;

use serde::{Deserialize, Serialize};
use Tabular::Storage::Table;
