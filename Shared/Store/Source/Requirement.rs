//! # Store::Requirement: what must hold of a landed factor, procedurally generated
//!
//! ## What this is
//!
//! The `Requirement` table: one record per obligation an Element's
//! plan/schema/selection generated for a subject - a projection file, a record
//! family, a boundary. Each requirement names a predicate, the expected value,
//! the gate that decides it, and its status (`Satisfied` / `Open` / `Refused` /
//! `Waived`).
//!
//! ## Why it exists
//!
//! Acceptance criteria written by hand per file drift like any other
//! hand-written table. The plan that generates a factor also generates the
//! requirement that says what must hold of it; the gate decides; the receipt
//! records the verdict.
//!
//! ## What it refuses
//!
//! - A requirement without a subject or a gate: an obligation nobody can
//!   evaluate is an opinion, not a requirement.
//! - A partial write: rows and metadata are replaced in one transaction.
//! - A row that does not decode: reported with its key, never skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Requirement/dev";

/// One obligation over one subject.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The Element that owns the requirement.
	pub Element:String,

	/// The requirement id within the Element.
	pub Id:String,

	/// What the requirement is about (e.g. `Element/Rest/Model/Services.md`).
	pub Subject:String,

	/// The named predicate the gate evaluates (e.g. `Projection_Current`).
	pub Predicate:String,

	/// The expected value (a digest, a set, a type name).
	pub Expected:String,

	/// The gate that decides it (e.g. `Model::Gate`).
	pub Gate:String,

	/// The plan/schema/selection that generated it.
	pub Source:String,

	/// `Satisfied` | `Open` | `Refused` | `Waived`.
	pub Status:String,
}

impl Type {
	/// The store key: one requirement id per Element.
	pub fn Key(&self) -> String { format!("{}/{}", self.Element, self.Id) }
}

/// Replace the requirement table with the records one derivation produced.
pub fn Write(
	Store:&Path,

	Requirements:&[Type],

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
			.open_table(Table::Requirement)
			.map_err(|Each| format!("{Each}"))?;

		let Owners:std::collections::BTreeSet<&str> =
			Requirements.iter().map(|Each| Each.Element.as_str()).collect();

		// Replace only the rows of the Elements being written: another
		// Element's requirements in the same table must survive.
		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.filter(|Key| {
				Key.split('/')
					.next()
					.map(|First| Owners.contains(First))
					.unwrap_or(false)
			})
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Requirements {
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
			"Rows":Requirements.len(),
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

	Ok(Requirements.len())
}

/// Every requirement record the store holds, sorted by key.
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

	if let Ok(At) = Read.open_table(Table::Requirement) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("requirement `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
