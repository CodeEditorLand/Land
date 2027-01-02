//! # LibraryStore::Build::Migration::Apply: apply safe projection schema changes: rewrite the stored id to `Declared` on a listed safe change, refuse unlisted changes and no-op otherwise

/// Apply the safe side of a schema change for one projection: when the
/// stored schema differs from `Declared` and `Change` is on `Safe_Changes`,
/// rewrite the stored schema id to `Declared` and return `Ok(true)`; an
/// unlisted change is refused by name; a matching or absent schema is a no-op
/// (`Ok(false)`).
pub fn Fn(
	Store: &Path,

	Projection: &str,

	Declared: &str,

	Change: &str,
) -> Result<bool, String> {
	S!(Guard(
		Operational::Migration::Safe::Fn(Change),
		format!("schema change `{Change}` is not on the safe allow-list")
	));

	if S!(Let_Some(Stored_Schema::Fn(Store, Projection)?, Stored, {
		return Ok(false);
	})) == Declared
	{
		return Ok(false);
	}

	crate::Foundation::Family::Write_Metadata::Fn(
		Store,
		&Tabular::Storage::Table::Metadata_For::Fn(Projection),
		&serde_json::json!({ "Schema": Declared, "Scope": "global" }),
	)?;

	Ok(true)
}

use super::*;
