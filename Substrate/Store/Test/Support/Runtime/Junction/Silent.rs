//! # LibraryStore::Test::Support::Runtime::Junction::Silent: a producer that realizes nothing
//!
//! ## Contract
//!
//! - `JunctionSilent`: a producer that returns success and realizes nothing,
//!   counting calls.

#[path = "Silent/ImplProducer.rs"]
pub mod ImplProducer;

#[path = "Silent/New.rs"]
pub mod New;

/// A producer that returns success and realizes nothing.
pub struct JunctionSilent {
	pub Calls: Cell<usize>,
}

use std::cell::Cell;
