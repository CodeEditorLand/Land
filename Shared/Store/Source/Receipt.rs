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

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Receipt/dev";

/// One recorded derivation run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The Element/owner that ran the derivation.
	pub Element:String,

	/// The run id (revision + output digest prefix, so a new revision
	/// appends).
	pub Id:String,

	/// The derivation rule that ran.
	pub Rule:String,

	/// The encoding revision the run read.
	pub Revision:String,

	/// The digest of what the run produced (projection text, tree, table
	/// digest).
	pub Output:String,

	/// The gate that decides the run.
	pub Gate:String,

	/// The verdict: `projected` | `admitted` | `refused`.
	pub Verdict:String,
}

impl Type {
	/// The store key: one run id per owner.
	pub fn Key(&self) -> String { format!("{}/{}", self.Element, self.Id) }
}

/// Record derivation runs (upsert by key: the journal grows, it is not
/// replaced).
pub fn Write(
	Store:&Path,

	Receipts:&[Type],

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => {
			redb::Database::create(Store)
				.map_err(|Each| format!("{}: {Each}", Store.display()))?
		},
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Receipt)
			.map_err(|Each| format!("{Each}"))?;

		for Each in Receipts {
			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}

		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
			"Derivation":Derivation,
			"Projection":Projection,
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For(Projection).as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Receipts.len())
}

/// Every receipt the store holds, sorted by key.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner =
		redb::Database::open(Store).map_err(|Each| format!("{Each}"))?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Receipt) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("receipt `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
