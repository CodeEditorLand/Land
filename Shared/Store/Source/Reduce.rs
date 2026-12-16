//! # Store::Reduce: in-memory reducers over record lists
//!
//! ## What this is
//!
//! The reductions every derivation repeats: sort-and-dedup by a key, and the
//! count of distinct referrers of a name (excluding the declaring file).
//!
//! ## Why it exists
//!
//! Each fact wrote its own sort/dedup loop; one generic reducer keeps the
//! ordering and dedup rule in one place, and it runs over values already in
//! memory - no I/O.
//!
//! ## What it refuses
//!
//! Nothing hidden: a reducer is a pure function over the slice it is given, so
//! the same rows always reduce to the same bytes.

use std::collections::{HashMap, HashSet};

/// Sort rows by a key and drop adjacent duplicates with the same key.
pub fn By_Key<T, K:Ord + PartialEq, F:Fn(&T) -> K>(
	Rows:Vec<T>,

	Key:F,
) -> Vec<T> {

	let mut Out = Rows;

	Out.sort_by(|A, B| Key(A).cmp(&Key(B)));

	Out.dedup_by(|A, B| Key(A) == Key(B));

	Out
}

/// How many distinct files reference a name, excluding the declaring file
/// itself.
pub fn Referrers(
	References:&HashMap<String, HashSet<String>>,

	Name:&str,

	Own:&str,
) -> usize {

	References
		.get(Name)
		.map(|Files| {
			let Self_ = if Files.contains(Own) { 1 } else { 0 };

			Files.len().saturating_sub(Self_)
		})
		.unwrap_or(0)
}
