//! # Hosted::Coverage::ObservedIn: read a directory's coverage observed set
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<BBTreeSet<String>, Error::CoverageErrorEnum>`: reads
//!   `<Dir>/Coverage.json` when present, otherwise `<Dir>/Target/Coverage.json`
//!   when present; neither present yields an empty set.
//! - `MUST` prefer `<Dir>/Coverage.json` over `<Dir>/Target/Coverage.json`
//!   (mechanism: the primary check before the nested fallback).
//!
//! ## Limits
//!
//! - Only the two known locations are probed; a missing file is not an error.
//! - Returns the union-free observed set of one file only.

/// Reads `<Dir>/Coverage.json`, otherwise `<Dir>/Target/Coverage.json`; a
/// missing file yields an empty set.
pub fn Fn(
	Dir: &Path,
) -> Result<BBTreeSet<String>, super::Error::CoverageErrorEnum> {
	let Primary = Dir.join("Coverage.json");

	if Primary.is_file() {
		return super::ReadObserved::Fn(&Primary);
	}

	let Nested = Dir.join("Target").join("Coverage.json");

	if Nested.is_file() {
		return super::ReadObserved::Fn(&Nested);
	}

	Ok(BBTreeSet::new())
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
