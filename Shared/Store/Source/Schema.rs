//! # Store::Schema: the declarations VSCode's source makes, as typed contracts
//!
//! ## What this is
//!
//! The `Schema` table: one record per TypeScript declaration (interface, type alias,
//! class, enum) in the pinned upstream source - its name, kind, module, line, file
//! digest, side, its members (name + signature text) and its holes (types this
//! derivation cannot resolve yet, named with what is expected).
//!
//! ## Why it exists
//!
//! Boundaries, traits and typed holes need the declaration surface, not just the
//! service ids. The record is evidence (module, line, digest, signature text) and model
//! (kind, members, holes) together; a hole is explicit and blocking, never a guess.
//!
//! ## What it refuses
//!
//! - A declaration without a name or module: refused at derivation.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Schema/dev";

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

/// One declaration from the pinned source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// `module#Name`.
	pub Id:String,

	/// `interface` | `type` | `class` | `enum`.
	pub Kind:String,

	pub Name:String,

	pub Module:String,

	pub Line:Option<u32>,

	pub SourceSha256:Option<String>,

	/// `browser` | `node` | `both` | `unknown`.
	pub Side:String,

	/// Heritage names (`extends` / `implements`), as written.
	pub Extends:Vec<String>,

	pub Members:Vec<Member>,

	pub Holes:Vec<Hole>,

	pub Derivation:String,
}

impl Type {
	pub fn Key(&self) -> &str {
		&self.Id
	}
}

/// Replace the schema table with the records one derivation produced.
pub fn Write(
	Store:&Path,

	Schemas:&[Type],

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,
) -> Result<usize, String> {
	let Inner = match redb::Database::open(Store) {
		Ok(Each) => Each,

		Err(_) => redb::Database::create(Store)
			.map_err(|Each| format!("{}: {Each}", Store.display()))?,
	};

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Schema)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| Each.ok().map(|(Key, _)| Key.value().to_string()))
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Schemas {
			let Bytes = serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}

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

	Ok(Schemas.len())
}

/// Every schema record the store holds, sorted by key.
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

	if let Ok(At) = Read.open_table(Table::Schema) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| format!("schema `{}`: {Problem}", Key.value()))?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(B.Key()));

	Ok(Out)
}
