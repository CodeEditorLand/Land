//! # LibraryStore::Test::Support::Runtime::Junction::Silent::New: construct a silent producer
//!
//! ## Contract
//!
//! - `New` creates a producer with zero calls.

use std::cell::Cell;

use super::Struct;

impl Struct {
	/// Create a silent producer.
	pub fn New() -> Self { Self { Calls:Cell::new(0) } }
}
