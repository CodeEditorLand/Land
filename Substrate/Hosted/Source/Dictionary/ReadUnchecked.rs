//! # Hosted::Dictionary::ReadUnchecked: read and leniently extract `surfaces`
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<BBTreeSet<String>, Error::DictionaryErrorEnum>`:
//!   reads and parses `Dictionary.json`, then extracts its `surfaces` entries
//!   through `Surfaces::Fn`.
//! - Refuses an unreadable or unparsable file as
//!   `Error::DictionaryErrorEnum::Read` / `Error::DictionaryErrorEnum::Parse`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A malformed `surfaces` shape yields an empty set, never an error.
//! - The shape error variant is never produced here.

/// Reads `Dictionary.json` and extracts its `surfaces` entries leniently.
pub fn Fn(
	Path: &Path,
) -> Result<BBTreeSet<String>, super::Error::DictionaryErrorEnum> {
	let Value = super::Value::Fn(Path)?;

	Ok(super::Surfaces::Fn(&Value))
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
