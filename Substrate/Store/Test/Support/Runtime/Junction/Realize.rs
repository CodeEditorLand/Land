//! # LibraryStore::Test::Support::Runtime::Junction::Realize: a producer that publishes the fixture tree
//!
//! ## Contract
//!
//! - `Struct`: a producer that publishes the fixture tree as `Rest/Tree`, counting calls.

pub mod ImplProducer;

pub mod New;

use std::cell::Cell;

/// A producer that publishes the fixture tree as `Rest/Tree`, counting calls.
pub struct Struct {
	pub Tree:String,

	pub Calls:Cell<usize>,
}
