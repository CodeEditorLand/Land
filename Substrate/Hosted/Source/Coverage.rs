//! # Hosted::Coverage: Coverage.json observed-surface loading
//!
//! ## Contract
//!
//! - `Canonical(Name) -> bool` reports whether `Name` is a canonical path
//!   surface containing `/` (e.g. `VSCodeAPI/...`, `ExtHostRPC/...`,
//!   `Node/...`); bare schema symbols are not canonical.
//! - `Observed(Value) -> BBTreeSet<String>` extracts the top-level `observed`
//!   string array leniently: a missing or mistyped array and non-string entries
//!   are ignored, empty and non-canonical names skipped, and names deduplicated
//!   and sorted.
//! - `Read_Observed(Path) -> Result<BBTreeSet<String>, Error>` reads and parses
//!   `Coverage.json`, then extracts its `observed` array.
//! - `Observed_In(Dir) -> Result<BBTreeSet<String>, Error>` reads
//!   `<Dir>/Coverage.json` when present, otherwise `<Dir>/Target/Coverage.json`
//!   when present; neither present yields an empty set.
//! - Refuses unreadable or malformed coverage files with an `Error` carrying
//!   the exact underlying message (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Only the top-level `observed` array is read; route, gap and policy keys
//!   are ignored.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// A coverage read or parse failure.
#[derive(Debug)]
pub enum Error {

	/// The file could not be read.
	Read(String),

	/// The file did not parse as JSON.
	Parse(String),
}

impl Error {

	/// The underlying failure message without a path prefix.
	pub fn Message(&self) -> &str {
		match self {
			Error::Read(Message) => Message,

			Error::Parse(Message) => Message,
		}
	}
}

/// Whether `Name` is a canonical path surface containing `/` (e.g.
/// `VSCodeAPI/...`, `ExtHostRPC/...`, `Node/...`).
pub fn Canonical(Name:&str) -> bool { Name.contains('/') }

/// Lenient top-level `observed` extraction: missing/mistyped arrays,
/// non-strings and non-canonical bare names are ignored.
pub fn Observed(Value:&Value) -> BBTreeSet<String> {

	Value
		.get("observed")
		.and_then(|Item| Item.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str())
				.filter(|Name| !Name.is_empty() && Canonical(Name))
				.map(|Name| Name.to_string())
				.collect()
		})
		.unwrap_or_default()
}

/// Reads `Coverage.json` and extracts its top-level `observed` array.
pub fn Read_Observed(Path:&Path) -> Result<BBTreeSet<String>, Error> {

	let Text = crate::File::Read(Path).map_err(Error::Read)?;

	let Value = crate::JSON::Parse(&Text).map_err(Error::Parse)?;

	Ok(Observed(&Value))
}

/// Reads `<Dir>/Coverage.json`, otherwise `<Dir>/Target/Coverage.json`; a
/// missing file yields an empty set.
pub fn Observed_In(Dir:&Path) -> Result<BBTreeSet<String>, Error> {

	let Primary = Dir.join("Coverage.json");

	if Primary.is_file() {
		return Read_Observed(&Primary);
	}

	let Nested = Dir.join("Target").join("Coverage.json");

	if Nested.is_file() {
		return Read_Observed(&Nested);
	}

	Ok(BBTreeSet::new())
}
