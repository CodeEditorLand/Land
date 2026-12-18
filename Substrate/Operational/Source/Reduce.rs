//! # Operational::Reduce: in-memory reducers over record lists
//!
//! ## Contract
//!
//! - `By_Key` MUST sort and dedup by key; the referrer-count reducer MUST count
//!   distinct referrers excluding the declaring file; both MUST be pure
//!   functions over the given slice.
//! - The same rows MUST always reduce to the same bytes.
//!
//! ## Limits
//!
//! - In-memory only; no I/O.
//! - One generic reducer owns ordering and dedup for every fact.

use std::collections::{HashMap, HashSet};

/// Sort rows by a key and drop adjacent duplicates with the same key.
pub fn By_Key<T, K:Ord + PartialEq, F:Fn(&T) -> K>(
	Row:Vec<T>,

	Key:F,
) -> Vec<T> {
	let mut Out = Row;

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
