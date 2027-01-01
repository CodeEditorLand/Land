//! # Factory::Report::Manifest::Len: record count
//!
//! ## Contract
//!
//! - `Struct::Len(&self) -> usize`: number of records.
//!
//! ## Limits
//!
//! - Counts the entries as held.

impl ReportManifest {

	/// Number of records.
	pub fn Len(&self) -> usize { self.Entries.len() }
}

use super::ReportManifest;
