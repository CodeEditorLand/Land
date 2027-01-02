//! # LibraryStore::Projection::Consumer::Write_With: replace the consumer table with the records one derivation produced and record the scan counters in the projection's metadata row

/// Replace the consumer table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Fn(
	Store: &std::path::Path,

	Row: &[Type],

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,
) -> Result<usize, String> {
	crate::Foundation::Family::Write_With::Fn(
		Store, Row, SCHEMA, Scanned, Skipped, Derivation, Projection, Write,
	)
}

use super::*;
