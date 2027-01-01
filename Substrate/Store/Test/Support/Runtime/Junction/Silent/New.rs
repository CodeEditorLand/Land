//! # LibraryStore::Test::Support::Runtime::Junction::Silent::New: construct a silent producer
//!
//! ## Contract
//!
//! - `New` creates a producer with zero calls.

impl JunctionSilent {
	/// Create a silent producer.
	pub fn New() -> Self { Self { Calls: Cell::new(0) } }
}

use std::cell::Cell;

use super::JunctionSilent;
