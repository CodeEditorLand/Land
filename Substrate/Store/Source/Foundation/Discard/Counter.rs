//! # LibraryStore::Foundation::Discard::Counter: the visitor state for the null scan

/// The AST visitor state.
#[derive(Default)]
pub(in super::super) struct DiscardCounter {
	pub(super) Silent: usize,

	pub(super) Typed: usize,
}

#[path = "Counter/ImplVisit.rs"]
pub mod ImplVisit;
