//! # Factory::Report::Manifest::Len: record count
//!
//! ## Contract
//!
//! - `Struct::Len(&self) -> usize`: number of records.
//!
//! ## Limits
//!
//! - Counts the entries as held.

use super::Struct;

impl Struct {
	/// Number of records.
	pub fn Len(&self) -> usize { self.Entries.len() }
}
