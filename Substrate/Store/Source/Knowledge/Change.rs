//! # LibraryStore::Knowledge::Change: provenance for edits to the code that builds the code
//!
//! ## Contract
//!
//! - `Change` rows MUST record one landed edit: path, before/after digests,
//!   owner predicate, and verifying gate, upserted by `Path@After`.
//! - A change without a path or after digest MUST be refused.
//! - The journal MUST record only what the owner requested, never anything
//!   about a person.
//!
//! ## Limits
//!
//! - The journal grows with every edit and never rewrites an earlier row.
//! - Generated files carry a provenance banner; hand-written Rust carries a
//!   `Change` row.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableTable;
use Tabular::Storage::Table;

Family! {

	Change,

	Schema: "Land.Knowledge.Change/dev",

	Table: Tabular::Storage::Table::Contract::Command::Change::Const,

	Title: "Changes",

	Projection: "changes",

	Append: true,

	Field {
		/// The path relative to the Land root (e.g.
		/// `Substrate/Store/Source/Library.rs`).
		Path: String,

		/// The digest of the file before the edit, or `unrecorded`/`absent`.
		Before: String,

		/// The digest of the file after the edit.
		After: String,

		/// What the owner requested: the predicate (goal/requirement/decision).
		#[serde(alias = "Reason")]
		Predicate: String,

		/// The gate that verified the edit (test name or command).
		Gate: String,

		/// `landed` | `unverified` | `reverted`.
		Verdict: String,

		/// When the edit landed (ISO-8601 date or datetime).
		At: String,
	},

	Key: |Each: &Type| format!("{}@{}", Each.Path, Each.After),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Path.is_empty() || Each.After.is_empty() {
			return Err(String::from(
				"a change needs a path and an after digest",
			));
		}

		Ok(())
	},

	Message: "every change names its path, before/after digests, predicate and gate",
}

#[path = "Change/Landed.rs"]
pub mod Landed;

#[path = "Change/Normalise.rs"]
pub mod Normalise;

