//! # LibraryStore::Foundation::Family::Write_With: replace one family table with the rows a derivation produced, writing only changed rows, and record the scan counters in the projection metadata row

/// Replace one family table with the rows a derivation produced (writing only
/// changed rows) and record the scan counters in the projection's metadata row
/// when that metadata changed. Returns the number of rows inserted or replaced.
pub fn Fn<T>(
	Store: &Path,

	Row: &[T],

	Schema: &str,

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,

	Write_Rows: fn(&Path, &[T]) -> Result<usize, String>,
) -> Result<usize, String> {
	let Count = Write_Rows(Store, Row)?;

	let Metadata = serde_json::json!({
		"Derivation":Derivation,
		"Projection":Projection,
		"Scanned":Scanned,
		"Schema":Schema,
		"Scope":"global",
		"Skipped":Skipped,
	});

	Write_Metadata::Fn(
		Store,
		&Tabular::Storage::Table::Metadata_For::Fn(Projection),
		&Metadata,
	)?;

	Ok(Count)
}

use super::*;
