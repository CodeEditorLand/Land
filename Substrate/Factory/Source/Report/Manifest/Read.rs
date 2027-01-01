//! # Factory::Report::Manifest::Read: read the manifest from a file
//!
//! ## Contract
//!
//! - `Struct::Read(<Path>) -> Result<Struct, String>`: reads a manifest from a
//!   file.
//!
//! ## Limits
//!
//! - Delegates parsing to `Parse::Fn`.

impl ReportManifest {
	/// Read a manifest from a file.
	pub fn Read(Path: &std::path::Path) -> Result<Self, String> {
		let Text = std::fs::read_to_string(Path).map_err(|Why| {
			format!("cannot read `{}`: {Why}", Path.display())
		})?;

		Self::Parse(&Text)
	}
}

use super::ReportManifest;
