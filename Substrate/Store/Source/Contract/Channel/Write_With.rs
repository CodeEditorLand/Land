//! # LibraryStore::Contract::Channel::Write_With: replace the channel table with the records one derivation produced and record the scan counters in the projection's metadata row

/// Replace the channel table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Fn(
	Store: &Path,

	Channels: &[Type],

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,
) -> Result<usize, String> {
	crate::Foundation::Family::Write_With::Fn(
		Store, Channels, SCHEMA, Scanned, Skipped, Derivation, Projection,
		Write,
	)
}

use super::*;
