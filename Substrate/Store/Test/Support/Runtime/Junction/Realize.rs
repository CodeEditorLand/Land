//! # LibraryStore::Test::Support::Runtime::Junction::Realize: a producer that publishes the fixture tree
//!
//! ## Contract
//!
//! - `JunctionRealize`: a producer that publishes the fixture tree as
//!   `Rest/Tree`, counting calls.

#[path = "Realize/ImplProducer.rs"]
pub mod ImplProducer;

#[path = "Realize/New.rs"]
pub mod New;

/// A producer that publishes the fixture tree as `Rest/Tree`, counting calls.
pub struct JunctionRealize {
	pub Tree: String,

	pub Calls: Cell<usize>,
}

use std::cell::Cell;
