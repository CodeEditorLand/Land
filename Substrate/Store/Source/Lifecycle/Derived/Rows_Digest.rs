//! # LibraryStore::Lifecycle::Derived::Rows_Digest

use super::*;

/// Digest of a table's rows read through its `Read`: the same canonical form
/// as `Family::Table_Digest` for families not registered in `Family::All()`.
pub(super) fn Fn<T:serde::Serialize>(
	Rows:&[T],

	Key:impl Fn(&T) -> String,
) -> String {
	::Tabular::Storage::Row::Digest::Fn(Rows, Key).unwrap_or_default()
}
