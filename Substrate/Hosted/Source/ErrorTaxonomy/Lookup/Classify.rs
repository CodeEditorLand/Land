//! # Hosted::ErrorTaxonomy::Lookup::Classify: resolve a code to its taxonomy row without failing

/// Resolve a code without failing: an unknown code yields the catch-all row.
pub fn Fn(Code: &str) -> &'static Struct {
	Find::Fn(Code).unwrap_or_else(Unknown::Fn)
}

use super::super::Entry::Struct;
use super::Find;
use super::Unknown;
