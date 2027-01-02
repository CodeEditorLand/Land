//! # LibraryStore::Lifecycle::Derived::Rows_Digest: digest of a table's rows read through its `Read`: the same canonical form as `Family::Table_Digest` for families not registered in `Family::All()`

/// Digest of a table's rows read through its `Read`: the same canonical form
/// as `Family::Table_Digest` for families not registered in `Family::All()`.
pub(super) fn Fn<T: serde::Serialize>(
	Rows: &[T],

	Key: impl Fn(&T) -> String,
) -> String {
	let Typed: Vec<Tabular::Record::Codec::Row> = Rows
		.iter()
		.filter_map(|Each| {
			crate::Foundation::Family::Codec::Project(&Key(Each), Each).ok()
		})
		.collect();

	Tabular::Storage::Row::Digest::Typed(&Typed, |Each| Each.Key.clone())
		.unwrap_or_default()
}

use super::*;
