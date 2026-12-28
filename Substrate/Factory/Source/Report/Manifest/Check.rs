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

impl Struct {

	/// Check every record in the manifest.
	pub fn Check(&self) -> Result<(), String> {
		for Record in &self.Entries {
			Record.Check()?;
		}

		Ok(())
	}
}

use super::Struct;
