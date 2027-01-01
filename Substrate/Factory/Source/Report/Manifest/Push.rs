//! # Factory::Report::Manifest::Push: append one record
//!
//! ## Contract
//!
//! - `Struct::Push(<Record>)`: appends one record.
//!
//! ## Limits
//!
//! - Appends in call order; no deduplication.

impl ReportManifest {
	/// Append one record.
	pub fn Push(&mut self, Record: super::super::Record::Struct) {
		self.Entries.push(Record);
	}
}

use super::ReportManifest;
