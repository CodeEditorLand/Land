//! # Tabular::Select: predicate filtering and keyed sorting
//!
//! ## Contract
//!
//! - `Select` MUST filter by predicate, then sort by projected key; `Sort_By`
//!   MUST sort in place by projected key.
//! - Keys MUST be `Ord`; the original row order MUST NOT matter after sorting.
//!
//! ## Limits
//!
//! - Generic over rows; no family names or store reads.

/// Filter rows by a predicate and sort by a projected key.
pub fn Select<T, K:Ord>(
	Rows:Vec<T>,

	Predicate:impl Fn(&T) -> bool,

	Key:impl Fn(&T) -> K,
) -> Vec<T> {

	let mut Out:Vec<T> =
		Rows.into_iter().filter(|Each| Predicate(Each)).collect();

	Sort_By(&mut Out, Key);

	Out
}

/// Sort rows in place by a projected key.
pub fn Sort_By<T, K:Ord>(Rows:&mut [T], Key:impl Fn(&T) -> K) {

	// Cache each projected key once instead of recomputing it on every
	// comparison: callers project owned tuples and strings, so the naive
	// comparator allocated two keys per comparison.
	Rows.sort_by_cached_key(|Each| Key(Each));
}
