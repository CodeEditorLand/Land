//! # Hosted::Coverage::ReadObserved: read `Coverage.json` observed surfaces
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<BBTreeSet<String>, Error::CoverageErrorEnum>`: reads
//!   and parses `Coverage.json`, then extracts its top-level `observed` array
//!   through `Observed::Fn`.
//! - Refuses an unreadable or malformed file as
//!   `Error::CoverageErrorEnum::Read` / `Error::CoverageErrorEnum::Parse`
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - A missing `observed` array yields an empty set, never an error.
//! - Reads the whole file into memory.

/// Reads `Coverage.json` and extracts its top-level `observed` array.
pub fn Fn(
	Path: &Path,
) -> Result<BBTreeSet<String>, super::Error::CoverageErrorEnum> {
	let Text = crate::File::Reads::Read::Fn(Path)
		.map_err(super::Error::CoverageErrorEnum::Read)?;

	let Value = crate::JSON::Parse::Fn(&Text)
		.map_err(super::Error::CoverageErrorEnum::Parse)?;

	Ok(super::Observed::Fn(&Value))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
