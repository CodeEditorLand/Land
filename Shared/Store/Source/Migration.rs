//! # Store::Migration: the schema-drift gate
//!
//! ## What this is
//!
//! `Stored_Schema(Store, Projection)` reads the `Schema` string a projection's
//! `Metadata/<projection>` row recorded when the table was last written.
//! `Drift(Store)` compares that against the family's current `SCHEMA` for every
//! public family with a projection and returns `(Family, Stored, Current)` for
//! each mismatch.
//!
//! ## Why it exists
//!
//! A closed allow-list of safe schema changes on republish, and a refusal for
//! the rest. Land writes a schema id (`Land.Knowledge.X/dev`) into
//! `Metadata/<projection>` on every write; when a family's declaration changes
//! without a migration or a version bump the stored and current strings differ,
//! and `Check` reports `Schema_Migration_Safe` by name instead of silently
//! serving rows that no longer match their declared shape.
//!
//! ## What it refuses
//!
//! - A family with no projection: skipped (no metadata row exists to compare).
//! - A store with no metadata row yet: skipped (nothing stored to drift from).

use std::path::Path;

/// The schema changes automatic migration allows without a migration step:
/// adding tables/indexes/auto-inc, dropping auto-inc or unique,
/// private-to-public, adding reducers, changing a cache policy.
pub const Safe_Changes:&[&str] = &[
	"AddTable",
	"AddIndex",
	"AddAutoInc",
	"RemoveAutoInc",
	"PrivateToPublic",
	"AddReducer",
	"RemoveUnique",
	"ChangeCachePolicy",
];

/// Whether a change kind is on the automatic-migration allow-list.
pub fn Safe(Change:&str) -> bool {
	Safe_Changes.iter().any(|Each| *Each == Change)
}

/// The schema string recorded for one projection, when the store has one.
pub fn Stored_Schema(
	Store:&Path,

	Projection:&str,
) -> Result<Option<String>, String> {
	let Key = crate::Table::Metadata_For(Projection);

	let Some(Bytes) = crate::Family::Read_Metadata(Store, &Key)? else {
		return Ok(None);
	};

	let Value:serde_json::Value = S!(Try(serde_json::from_slice(&Bytes)))?;

	Ok(Value
		.get("Schema")
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string()))
}

/// Every public family whose stored projection schema differs from its
/// current `SCHEMA`, as `(Family, Stored, Current)`.
pub fn Drift(Store:&Path) -> Result<Vec<(String, String, String)>, String> {
	let mut Out:Vec<(String, String, String)> = Vec::new();

	for Each in crate::Family::Public() {
		let Some(Projection) = Each.Projection else {
			continue;
		};

		let Some(Stored) = Stored_Schema(Store, Projection)? else {
			continue;
		};

		if Stored != Each.Schema {
			Out.push((Each.Name.to_string(), Stored, Each.Schema.to_string()));
		}
	}

	Ok(Out)
}
