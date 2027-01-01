//! # TestSupport::Stage::Marker_Count: count recorded stage markers
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Namespace>, <Name>) -> usize` counts manager entries whose
//!   namespace and name match.
//!
//! ## Limits
//!
//! - Read-only; counts entries, not valid markers.

/// Count recorded stage markers for one namespace/name pair.
pub fn Fn(Root: &Path, Namespace: &str, Name: &str) -> usize {
	Manager_Of(Root)
		.Entries()
		.into_iter()
		.filter(|Each| Each.Namespace == Namespace && Each.Name == Name)
		.count()
}

use std::path::Path;

use Hosted::Stage::Cache::Manager_Of;
