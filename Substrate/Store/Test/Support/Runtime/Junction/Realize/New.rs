//! # LibraryStore::Test::Support::Runtime::Junction::Realize::New: construct a realizing producer
//!
//! ## Contract
//!
//! - `New` creates a producer with zero calls.

impl JunctionRealize {
	/// Create a producer that publishes the given tree text.
	pub fn New(Tree: String) -> Self { Self { Calls: Cell::new(0), Tree } }
}

use std::cell::Cell;

use super::JunctionRealize;
