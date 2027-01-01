//! # Operational::Reduce::By_Key: sort and dedup rows by key
//!
//! ## Contract
//!
//! - `Fn(Row, Key) -> Vec<T>` MUST sort rows by a key and drop adjacent
//!   duplicates with the same key; the same rows MUST always reduce to the same
//!   bytes.
//!
//! ## Limits
//!
//! - In-memory only; no I/O.

/// Sort rows by a key and drop adjacent duplicates with the same key.
pub fn Fn<T, K: Ord + PartialEq, F: Fn(&T) -> K>(
	Row: Vec<T>,

	Key: F,
) -> Vec<T> {
	let mut Out = Row;

	Out.sort_by(|A, B| Key(A).cmp(&Key(B)));

	Out.dedup_by(|A, B| Key(A) == Key(B));

	Out
}
