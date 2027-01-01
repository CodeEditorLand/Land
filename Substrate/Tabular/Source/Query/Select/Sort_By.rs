//! # Tabular::Query::Select::Sort_By: Sort_By

/// Sort rows in place by a projected key.
pub fn Fn<T, K: Ord>(Rows: &mut [T], Key: impl Fn(&T) -> K) {
	// Cache each projected key once instead of recomputing it on every
	// comparison: callers project owned tuples and strings, so the naive
	// comparator allocated two keys per comparison.
	Rows.sort_by_cached_key(|Each| Key(Each));
}
