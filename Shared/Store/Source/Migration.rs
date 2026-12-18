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

	let Bytes = S!(Let_Some(crate::Family::Read_Metadata(Store, &Key)?, Bytes, {
		return Ok(None);
	}));

	let Value:serde_json::Value = S!(Try(serde_json::from_slice(&Bytes)))?;

	Ok(Value
		.get("Schema")
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.to_string()))
}

/// Apply the safe side of a schema change for one projection: when the
/// stored schema differs from `Declared` and `Change` is on `Safe_Changes`,
/// rewrite the stored schema id to `Declared` and return `Ok(true)`; an
/// unlisted change is refused by name; a matching or absent schema is a no-op
/// (`Ok(false)`).
pub fn Apply(
	Store:&Path,

	Projection:&str,

	Declared:&str,

	Change:&str,
) -> Result<bool, String> {
	S!(Guard(
		Safe(Change),
		format!(
			"schema change `{Change}` is not on the safe allow-list"
		)
	));

	let Stored = S!(Let_Some(Stored_Schema(Store, Projection)?, Stored, {
		return Ok(false);
	}));

	if Stored == Declared {
		return Ok(false);
	}

	let Key = crate::Table::Metadata_For(Projection);

	crate::Family::Write_Metadata(
		Store,
		&Key,
		&serde_json::json!({ "Schema": Declared, "Scope": "global" }),
	)?;

	Ok(true)
}

/// Every public family whose stored projection schema differs from its
/// current `SCHEMA`, as `(Family, Stored, Current)`.
pub fn Drift(Store:&Path) -> Result<Vec<(String, String, String)>, String> {
	let mut Out:Vec<(String, String, String)> = Vec::new();

	for Each in crate::Family::Public() {
		let Projection = S!(Let_Some(Each.Projection, Projection, { continue; }));

		let Stored = S!(Let_Some(Stored_Schema(Store, Projection)?, Stored, {
			continue;
		}));

		if Stored != Each.Schema {
			Out.push((Each.Name.to_string(), Stored, Each.Schema.to_string()));
		}
	}

	Ok(Out)
}
