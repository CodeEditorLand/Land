//! # LibraryStore::Runtime::Junction::Verify

/// Check that the bytes at one record's address still hash to its digest.
///
/// The stored address is located against the Land root - the same root
/// `Publish` wrote it relative to - so a record can be read from wherever the
/// consumer runs.
pub(super) fn Fn(
	Store:&Path,

	One:&crate::Runtime::Publish::Published::Struct,
) -> Result<(), String> {

	let Path = Tabular::Storage::Address::Locate::Fn(Store, &One.At)?;

	let Actual = crate::Runtime::Publish::Digest::Fn(&Path)
		.map_err(|Why| format!("address unreadable: {Why}"))?;

	if Actual != One.Digest {
		let Short = |Text:&str| -> String { Text.chars().take(12).collect() };

		return Err(format!(
			"digest mismatch: record {}, bytes {}",

			Short(&One.Digest),

			Short(&Actual)
		));
	}

	Ok(())
}

use super::*;
