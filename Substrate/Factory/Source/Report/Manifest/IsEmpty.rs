//! # Factory::Report::Manifest::IsEmpty: whether the manifest is empty
//!
//! ## Contract
//!
//! - `Struct::Is_Empty(&self) -> bool`: whether the manifest holds no records.
//!
//! ## Limits
//!
//! - True iff `Len` is zero.

impl ReportManifest {

	/// Whether the manifest holds no records.
	pub fn Is_Empty(&self) -> bool { self.Entries.is_empty() }
}

use super::ReportManifest;
