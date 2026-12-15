//! # Store::Receipt: what one derivation run did, recorded as a journal entry
//!
//! ## What this is
//!
//! The `Receipt` table: one row per derivation run - which rule ran, on which
//! encoding revision, what output digest it produced, which gate decides it,
//! and the verdict. Rows are upserted by `Element/Id`, so a later run on a new
//! revision adds to the log instead of overwriting the old one.
//!
//! ## Why it exists
//!
//! Requirements say what must hold; the receipt says what actually happened and
//! what was proven. Kept by `(revision, digest)`, the receipts are the
//! accumulating journal of the provenance log - a later reader can ask what was
//! believed at revision X.
//!
//! ## What it refuses
//!
//! - A receipt without a rule or revision: an unattributed run is not evidence.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::ReadableDatabase;

use crate::Table;

crate::Family! {
	Receipt,
	Schema: "Land.Knowledge.Receipt/dev",
	Table: Receipt,
	Title: "Receipts",
	Projection: "receipts",
	Append: true,
	Fields {
		/// The Element/owner that ran the derivation.
		Element: String,
		/// The run id (revision + output digest prefix, so a new revision
		/// appends).
		Id: String,
		/// The derivation rule that ran.
		Rule: String,
		/// The encoding revision the run read.
		Revision: String,
		/// The digest of what the run produced (projection text, tree, table
		/// digest).
		Output: String,
		/// The gate that decides the run.
		Gate: String,
		/// The verdict: `projected` | `admitted` | `refused`.
		Verdict: String,
	},
	Key: |Each: &Type| format!("{}/{}", Each.Element, Each.Id),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Rule.is_empty() || Each.Revision.is_empty() {
			return Err(String::from(
				"a receipt needs a rule and a revision",
			));
		}

		Ok(())
	},
	Message: "every receipt names its element, id, rule, revision, output, gate and verdict",
}

/// Record derivation runs (upsert by key: the journal grows, it is not
/// replaced) and name the derivation and projection that produced them.
pub fn Write_With(
	Store:&Path,

	Receipts:&[Type],

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Count = Write(Store, Receipts)?;

	let Inner = crate::Open::Write(Store)?;

	let Write_Txn = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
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
