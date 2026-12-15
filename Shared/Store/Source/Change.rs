//! # Store::Change: provenance for edits to the code that builds the code
//!
//! ## What this is
//!
//! The `Change` journal: one row per landed edit to Land source (hand-written Rust or
//! generated) - the path, before/after digests, what the owner requested (the predicate),
//! and the gate that verified it. Rows are upserted by `Path@After`, so the journal
//! grows with every edit and never rewrites an earlier one.
//!
//! ## Why it exists
//!
//! The derivation journal records what was derived from VSCode; requirements record
//! what must hold of the helpers. Neither recorded edits to the build inputs themselves
//! (`Store/Source/Library.rs`, `Model.rs`, ...). This closes the asymmetry: generated
//! files carried a provenance banner, hand-written Rust carried nothing.
//!
//! ## What it refuses
//!
//! - A change without a path or an after digest: refused, because it names nothing.
//! - Anything but the request: the journal records what the owner requested, nothing
//!   about a person.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Change/dev";

/// One landed edit to Land source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The path relative to the Land root (e.g. `Shared/Store/Source/Library.rs`).
	pub Path:String,

	/// The digest of the file before the edit, or `unrecorded`/`absent`.
	pub Before:String,

	/// The digest of the file after the edit.
	pub After:String,

	/// What the owner requested: the predicate (goal/requirement/decision).
	#[serde(alias = "Reason")]
	pub Predicate:String,

	/// The gate that verified the edit (test name or command).
	pub Gate:String,

	/// `landed` | `unverified` | `reverted`.
	pub Verdict:String,

	/// When the edit landed (ISO-8601 date or datetime).
	pub At:String,
}

impl Type {
	/// The store key: one journal entry per path and after digest.
	pub fn Key(&self) -> String {
		format!("{}@{}", self.Path, self.After)
	}
}

/// Append (upsert) change records to the journal.
pub fn Write(Store:&Path, Changes:&[Type]) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Change)
			.map_err(|Each| format!("{Each}"))?;

		for Each in Changes {
			if Each.Path.is_empty() || Each.After.is_empty() {
				return Err(String::from("a change needs a path and an after digest"));
			}

			let Bytes = serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}

		let Metadata = serde_json::json!({
			"Schema":SCHEMA,
			"Scope":"global",
		});

		let MetadataBytes =
			serde_json::to_vec(&Metadata).map_err(|Each| format!("{Each}"))?;

		let mut Meta = Write
			.open_table(Table::Metadata)
			.map_err(|Each| format!("{Each}"))?;

		Meta.insert(
			Table::Metadata_For("changes").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Changes.len())
}

/// Record one edit with the after digest computed from the file at `Root/Path`.
///
/// The reusable helper: any crate or Element in the monorepo calls this after an edit
/// (or its build step does), so the change journal needs no separate digest tool.
pub fn Landed(
	Store:&Path,

	Root:&Path,

	Path:&str,

	Before:&str,

	Predicate:&str,

	Gate:&str,

	Verdict:&str,

	At:&str,
) -> Result<usize, String> {
	let At_Path = Root.join(Path);

	let Text = std::fs::read_to_string(&At_Path)
		.map_err(|Each| format!("{}: {Each}", At_Path.display()))?;

	let After = crate::Model::Digest_Of(&Text);

	Write(
		Store,
		&[Type {
			Path:Path.to_string(),

			Before:Before.to_string(),

			After,

			Predicate:Predicate.to_string(),

			Gate:Gate.to_string(),

			Verdict:Verdict.to_string(),

			At:At.to_string(),
		}],
	)
}

/// Rewrite every stored row in the current shape (drops legacy fields from the stored
/// JSON; the key stays `Path@After`).
pub fn Normalise(Store:&Path) -> Result<usize, String> {
	let Rows = Read(Store)?;

	let Inner = redb::Database::open(Store).map_err(|Each| format!("{Each}"))?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Change)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| Each.ok().map(|(Key, _)| Key.value().to_string()))
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for One in &Rows {
			let Bytes = serde_json::to_vec(One).map_err(|Each| format!("{Each}"))?;

			At.insert(One.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every change record the store holds, sorted by path then time.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner = redb::Database::open(Store).map_err(|Each| format!("{Each}"))?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Change) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("change `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| (A.At.clone(), A.Path.clone(), A.After.clone()).cmp(&(B.At.clone(), B.Path.clone(), B.After.clone())));

	Ok(Out)
}
