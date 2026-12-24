//! # LibraryStore::Foundation::Discard::Counter: the visitor state for the null scan

/// The AST visitor state.
#[derive(Default)]
pub(in super::super) struct Struct {
	Silent:usize,

	Typed:usize,
}

pub mod ImplVisit;
