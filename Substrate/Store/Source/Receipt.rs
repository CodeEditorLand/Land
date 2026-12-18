//! # Store::Receipt: what one derivation run did, recorded as a journal entry
//!
//! ## Contract
//!
//! - `Receipt` rows MUST record one derivation run: rule, encoding revision,
//!   output digest, gate and verdict, upserted by `Element/Id`.
//! - A receipt without a rule or revision MUST be refused; a row that does not
//!   decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - Kept by `(revision, digest)` as an accumulating journal; a later run adds
//!   to the log.
//! - No unattributed run is evidence.

use std::path::Path;

use crate::Table;

Family! {

	Receipt,

	Schema: "Land.Knowledge.Receipt/dev",

	Table: Receipt,

	Title: "Receipts",

	Projection: "receipts",

	Visibility: Internal,

	Append: true,

	Field {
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

	let Write_Txn = S!(Try(Inner.begin_write()))?;

	{
		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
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
