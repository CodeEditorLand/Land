//! # LibraryStore::Foundation::Family::Sort_By: sort rows in place by a projected key: the shared tail of every `For_*` / `Reading` helper

/// Sort rows in place by a projected key: the shared tail of every `For_*`
/// / `Reading` helper.
pub fn Fn<T, K: Ord>(Rows: &mut [T], Key: impl Fn(&T) -> K) {
	Tabular::Query::Select::Sort_By::Fn(Rows, Key);
}

use super::*;
