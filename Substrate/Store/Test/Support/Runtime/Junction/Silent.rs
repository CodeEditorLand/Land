//! # LibraryStore::Test::Support::Runtime::Junction::Silent: a producer that realizes nothing
//!
//! ## Contract
//!
//! - `Struct`: a producer that returns success and realizes nothing, counting calls.

pub mod ImplProducer;

pub mod New;

use std::cell::Cell;

/// A producer that returns success and realizes nothing.
pub struct Struct {
	pub Calls:Cell<usize>,
}
