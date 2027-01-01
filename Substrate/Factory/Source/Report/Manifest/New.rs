//! # Factory::Report::Manifest::New: empty manifest
//!
//! ## Contract
//!
//! - `Struct::New() -> Struct`: builds an empty manifest.
//!
//! ## Limits
//!
//! - Empty only.

impl ReportManifest {

	/// Build an empty manifest.
	pub fn New() -> Self { Self::default() }
}

use super::ReportManifest;
