//! # LibraryStore::Contract::Service::Write_With: replace the service table with the records one derivation produced and record the scan counters in the projection's metadata row

/// Replace the service table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Fn(
	Store: &Path,

	Services: &[Type],

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,
) -> Result<usize, String> {
	crate::Foundation::Family::Write_With::Fn(
		Store, Services, SCHEMA, Scanned, Skipped, Derivation, Projection,
		Write,
	)
}

use super::*;
