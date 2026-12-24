//! # LibraryStore::Foundation::Family::Write_With

use super::*;

/// Replace one family table with the rows a derivation produced and record the
/// scan counters in the projection's metadata row.
pub fn Fn<T>(
	Store:&Path,

	Row:&[T],

	Schema:&str,

	Scanned:usize,

	Skipped:usize,

	Derivation:&str,

	Projection:&str,

	Write_Rows:fn(&Path, &[T]) -> Result<usize, String>,
) -> Result<usize, String> {
	let Count = Write_Rows::Fn(Store, Row)?;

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
