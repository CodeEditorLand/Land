//! # Factory::Report::Manifest::Check: check every record
//!
//! ## Contract
//!
//! - `Struct::Check(&self) -> Result<(), String>`: checks every record in the
//!   manifest.
//!
//! ## Limits
//!
//! - Stops at the first record refusal.

impl ReportManifest {

	/// Check every record in the manifest.
	pub fn Check(&self) -> Result<(), String> {
		for Record in &self.Entries {
			super::super::Record::Check::Fn(Record)?;
		}

		Ok(())
	}
}

use super::ReportManifest;
