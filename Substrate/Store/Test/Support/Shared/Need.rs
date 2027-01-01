//! # LibraryStore::Test::Support::Shared::Need: a need with no variant constraint
//!
//! ## Contract
//!
//! - `Fn` builds a `Need` row from `From`, `Kind` and `Variant`.

/// A need with no variant constraint.
pub fn Fn(
	From: &'static str,

	Kind: &'static str,

	Variant: &'static str,
) -> LibraryStore::Runtime::Poll::Need::PollNeed<'static> {
	LibraryStore::Runtime::Poll::Need::PollNeed { From, Kind, Variant }
}
