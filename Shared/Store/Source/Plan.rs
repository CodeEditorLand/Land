//! # Store::Plan: derivation plans, held as records (no JSON file)
//!
//! ## What this is
//!
//! The `Plan` table: a named derivation plan (e.g. `Editor`), its schema, revision,
//! text, digest and derivation. The text is what the generator reads; the digest pins
//! it; the row replaces a committed plan file.
//!
//! ## Why it exists
//!
//! Mountain's `Plan/Editor.json` was a JSON plan file read by its build script - the
//! last JSON plan in the tree. A plan is a fact like any other: it lives in redb and
//! the build script reads it from the store, so no JSON file can drift from the facts.
//!
//! ## What it refuses
//!
//! - A plan without an id or text: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Plan/dev";

/// One derivation plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Schema:String,

	pub Revision:String,

	pub Text:String,

	pub Digest:String,

	pub Derivation:String,
}

impl Type {
	/// The store key: the plan id.
	pub fn Key(&self) -> String {
		self.Id.clone()
	}
}

/// Append (upsert) plan records.
pub fn Write(Store:&Path, Plans:&[Type]) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Plan)
			.map_err(|Each| format!("{Each}"))?;

		for Each in Plans {
			if Each.Id.is_empty() || Each.Text.is_empty() {
				return Err(String::from("a plan needs an id and a text"));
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
			Table::Metadata_For("plans").as_str(),
			MetadataBytes.as_slice(),
		)
		.map_err(|Each| format!("{Each}"))?;
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Plans.len())
}

/// Every plan record the store holds, sorted by id.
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

	if let Ok(At) = Read.open_table(Table::Plan) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("plan `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Ingest a plan file into the store: read the text, digest it, upsert the row.
pub fn Ingest(
	Store:&Path,
	Id:&str,
	File:&Path,
	Revision:&str,
	Derivation:&str,
) -> Result<usize, String> {
	let Text = std::fs::read_to_string(File)
		.map_err(|Each| format!("{}: {Each}", File.display()))?;

	let Digest = crate::Model::Digest_Of(&Text);

	Write(
		Store,
		&[Type {
			Id:Id.to_string(),

			Schema:String::from("Land.BehaviouralIR/0"),

			Revision:Revision.to_string(),

			Text,

			Digest,

			Derivation:Derivation.to_string(),
		}],
	)
}
