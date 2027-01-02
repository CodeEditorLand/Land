//! # LibraryStore::Contract::Schema::Write_With: replace the schema table with the records one derivation produced and record the scan counters in the projection's metadata row

/// Replace the schema table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Fn(
	Store: &Path,

	Schemas: &[Type],

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,
) -> Result<usize, String> {
	crate::Foundation::Family::Write_With::Fn(
		Store, Schemas, SCHEMA, Scanned, Skipped, Derivation, Projection, Write,
	)
}

use super::*;
